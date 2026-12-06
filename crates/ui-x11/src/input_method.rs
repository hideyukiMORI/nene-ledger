//! X11 の入力メソッド（XIM）とのやり取りを運ぶ（FR-020・ADR 0026・GitHub Issue #749）。
//!
//! root の `XIM_SERVERS` から動いているサーバを探し、通信用の窓と `ClientMessage` で伝言を運ぶ（X の転送）。伝言の
//! 中身は [`XimClient`] が決める。サーバが居ない・途中で居なくなったら何もしない（keysym から打つ従来の経路になる）。

use std::sync::Arc;

use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    AtomEnum, ChangeWindowAttributesAux, ClientMessageEvent, ConnectionExt, CreateWindowAux,
    EventMask, KeyPressEvent, PropMode, Window, WindowClass,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

use crate::ui_failure::UiFailure;
use crate::xim_atoms::XimAtoms;
use crate::xim_client::XimClient;
use crate::xim_effect::XimEffect;
use crate::xim_link::{MESSAGE_LIMIT, XimLink};

/// 1 つの `ClientMessage` で運べる伝言の長さ。これを超える伝言は相手の窓の属性に置く。
const INLINE_BYTES: usize = 20;
/// `XIM_SERVERS` から読むサーバの名前の数の上限。
const SERVER_NAMES: u32 = 64;

/// X11 の入力メソッドとのやり取り。つながっていなければ `link` は `None`。
#[derive(Debug)]
pub(crate) struct InputMethod {
    connection: Arc<RustConnection>,
    atoms: XimAtoms,
    link: Option<XimLink>,
    /// 属性に置いて送った長い伝言の数（属性の名前を順に替えるため）。
    sent_long: usize,
    root: Window,
    /// 入力を受ける窓。
    window: Window,
    /// サーバに名乗るロケール。
    locale: String,
    /// 窓に焦点があるか（つなぎ直したサーバにも知らせる）。
    focused: bool,
}

impl InputMethod {
    /// 動いている XIM サーバを探し、居れば接続の合図を送る。入力を受ける窓は `window`、名乗るロケールは `locale`。
    /// サーバが居なければ、つながらないまま返す。
    pub(crate) fn open(
        connection: Arc<RustConnection>,
        (root, window): (Window, Window),
        locale: &str,
    ) -> Result<Self, UiFailure> {
        let atoms = XimAtoms::intern(&connection)?;
        let mut method = Self {
            connection,
            atoms,
            link: None,
            sent_long: 0,
            root,
            window,
            locale: String::from(locale),
            focused: false,
        };
        // サーバが後から立ち上がった（立ち上がり直した）ら分かるように、root の属性の変化を受ける。
        method.connection.change_window_attributes(
            root,
            &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE),
        )?;
        method.connect()?;
        Ok(method)
    }

    /// 動いているサーバが居れば、接続の合図を送る。居なければ何もしない。
    fn connect(&mut self) -> Result<(), UiFailure> {
        let Some(owner) = self.server() else {
            return Ok(());
        };
        let mut client = XimClient::new(self.window, self.locale.as_bytes());
        client.set_focus(self.focused);
        self.greet(owner, client)
    }

    /// 動いているサーバの窓（`XIM_SERVERS` に並んだ名前のうち、持ち主が居る最初のもの）。
    fn server(&self) -> Option<Window> {
        let names = self
            .connection
            .get_property(
                false,
                self.root,
                self.atoms.servers(),
                AtomEnum::ATOM,
                0,
                SERVER_NAMES,
            )
            .ok()?
            .reply()
            .ok()?;
        names.value32()?.find_map(|name| {
            let owner = self
                .connection
                .get_selection_owner(name)
                .ok()?
                .reply()
                .ok()?
                .owner;
            (owner != x11rb::NONE).then_some(owner)
        })
    }

    /// 通信用の窓を作り、サーバの窓 `owner` が消えたら分かるようにして、接続の合図を送る。
    fn greet(&mut self, owner: Window, client: XimClient) -> Result<(), UiFailure> {
        let own = self.connection.generate_id()?;
        self.connection.create_window(
            0,
            own,
            self.root,
            0,
            0,
            1,
            1,
            0,
            WindowClass::INPUT_ONLY,
            x11rb::COPY_FROM_PARENT,
            &CreateWindowAux::new(),
        )?;
        self.watch(owner)?;
        let hello = ClientMessageEvent::new(32, owner, self.atoms.xconnect(), [own, 0, 0, 0, 0]);
        self.connection
            .send_event(false, owner, EventMask::NO_EVENT, hello)?;
        self.connection.flush()?;
        self.link = Some(XimLink::new(own, owner, client));
        Ok(())
    }

    /// サーバの窓 `window` が消えたら知らせてもらう。
    fn watch(&self, window: Window) -> Result<(), UiFailure> {
        self.connection.change_window_attributes(
            window,
            &ChangeWindowAttributesAux::new().event_mask(EventMask::STRUCTURE_NOTIFY),
        )?;
        Ok(())
    }

    /// XIM のイベントなら受けて、画面に求めることを返す。XIM のイベントでなければ `None`。
    pub(crate) fn handle(&mut self, event: &Event) -> Result<Option<Vec<XimEffect>>, UiFailure> {
        let Some(link) = self.link.as_mut() else {
            return self.server_appeared(event).map(|()| None);
        };
        if let Some((window, destroyed)) = structure_window(event) {
            if !link.is_server(window) {
                return Ok(None);
            }
            return Ok(Some(if destroyed {
                self.drop_link()
            } else {
                Vec::new()
            }));
        }
        let Event::ClientMessage(message) = event else {
            return Ok(None);
        };
        if message.window != link.own() {
            return Ok(None);
        }
        let effects = self.message(message);
        self.flush()?;
        Ok(Some(effects))
    }

    /// つながっていない間に root の `XIM_SERVERS` が変わったら、サーバを探し直してつなぐ。
    fn server_appeared(&mut self, event: &Event) -> Result<(), UiFailure> {
        if let Event::PropertyNotify(notify) = event
            && notify.window == self.root
            && notify.atom == self.atoms.servers()
        {
            self.connect()?;
        }
        Ok(())
    }

    /// こちらの通信用の窓に届いた `ClientMessage` を受ける。
    fn message(&mut self, message: &ClientMessageEvent) -> Vec<XimEffect> {
        let Some(link) = self.link.as_mut() else {
            return Vec::new();
        };
        let longs = message.data.as_data32();
        if message.type_ == self.atoms.xconnect() {
            // 転送の版は 0（`ClientMessage` と属性）だけを話す。ほかの版を名乗るサーバとはつながない。
            if longs.get(1) != Some(&0) {
                return self.drop_link();
            }
            link.accept(longs.first().copied().unwrap_or(x11rb::NONE));
            return Vec::new();
        }
        if message.type_ == self.atoms.more() {
            link.push(&message.data.as_data8());
            return Vec::new();
        }
        if message.type_ != self.atoms.protocol() {
            return Vec::new();
        }
        let bytes = if message.format == 8 {
            message.data.as_data8().to_vec()
        } else {
            let (own, property) = (link.own(), longs.get(1).copied().unwrap_or(x11rb::NONE));
            self.take_property(own, property)
        };
        self.link
            .as_mut()
            .map_or_else(Vec::new, |receiving| receiving.finish(&bytes))
    }

    /// 長い伝言が置かれた属性を読んで消す。読めなければ空。
    fn take_property(&self, window: Window, property: u32) -> Vec<u8> {
        let length = u32::try_from(MESSAGE_LIMIT / 4).unwrap_or(u32::MAX);
        self.connection
            .get_property(true, window, property, AtomEnum::ANY, 0, length)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .map_or_else(Vec::new, |reply| reply.value)
    }

    /// クライアントが溜めた伝言を送る。続けられなくなっていたら、つながりを捨てる。
    fn flush(&mut self) -> Result<(), UiFailure> {
        let Some(link) = self.link.as_mut() else {
            return Ok(());
        };
        if link.client().is_lost() {
            let _effects = self.drop_link();
            return Ok(());
        }
        let Some(peer) = link.peer() else {
            return Ok(());
        };
        let messages = link.client().take_outgoing();
        for message in &messages {
            self.send(peer, message)?;
        }
        self.connection.flush()?;
        Ok(())
    }

    /// 伝言 1 つを送る。20 バイトまでは `ClientMessage` にそのまま、超えるなら相手の窓の属性に足して長さと名前を告げる
    /// （属性の名前は伝言ごとに替える）。
    fn send(&mut self, peer: Window, message: &[u8]) -> Result<(), UiFailure> {
        let event = if message.len() <= INLINE_BYTES {
            let mut inline = [0_u8; INLINE_BYTES];
            for (slot, byte) in inline.iter_mut().zip(message) {
                *slot = *byte;
            }
            ClientMessageEvent::new(8, peer, self.atoms.protocol(), inline)
        } else {
            let property = self.atoms.outgoing(self.sent_long);
            self.sent_long = self.sent_long.wrapping_add(1);
            self.connection.change_property8(
                PropMode::APPEND,
                peer,
                property,
                AtomEnum::STRING,
                message,
            )?;
            let length = u32::try_from(message.len())?;
            let notice = [length, property, 0, 0, 0];
            ClientMessageEvent::new(32, peer, self.atoms.protocol(), notice)
        };
        self.connection
            .send_event(false, peer, EventMask::NO_EVENT, event)?;
        Ok(())
    }

    /// つながりを捨てる（サーバが居なくなった・続けられない）。出ていた確定前の文字列は消す。
    fn drop_link(&mut self) -> Vec<XimEffect> {
        let Some(link) = self.link.take() else {
            return Vec::new();
        };
        // 窓を消す求めが拒まれても（接続が切れているなど）、次のイベントの待ちで分かる。
        let _destroyed = self.connection.destroy_window(link.own());
        // サーバの窓の知らせを、もう受けない（消えた窓への求めは失敗の知らせになるだけ）。
        let _unwatched = self.connection.change_window_attributes(
            link.owner(),
            &ChangeWindowAttributesAux::new().event_mask(EventMask::NO_EVENT),
        );
        vec![XimEffect::Compose(None)]
    }

    /// 種類 `kind` のキーのイベントをサーバへ転送する。転送したら `true`（こちらでは扱わない）。
    pub(crate) fn forward_key(
        &mut self,
        kind: u32,
        key: &KeyPressEvent,
    ) -> Result<bool, UiFailure> {
        let forwarded = self
            .link
            .as_mut()
            .is_some_and(|link| link.client().forward_key(kind, &<[u8; 32]>::from(key)));
        self.flush()?;
        Ok(forwarded)
    }

    /// 窓に焦点が来た（`focused`）・去った。
    pub(crate) fn set_focus(&mut self, focused: bool) -> Result<(), UiFailure> {
        self.focused = focused;
        if let Some(link) = self.link.as_mut() {
            link.client().set_focus(focused);
        }
        self.flush()
    }

    /// 打っている所（窓の中の点）を知らせる。
    pub(crate) fn place(&mut self, spot: (i16, i16)) -> Result<(), UiFailure> {
        if let Some(link) = self.link.as_mut() {
            link.client().place(spot);
        }
        self.flush()
    }
}

/// 窓の構造の知らせ（消えた・動いたなど）なら、その窓と、消えた知らせかどうか。サーバの窓の分は中身へ回さない。
fn structure_window(event: &Event) -> Option<(Window, bool)> {
    if let Event::DestroyNotify(notify) = event {
        return Some((notify.window, true));
    }
    let window = if let Event::ConfigureNotify(notify) = event {
        notify.window
    } else if let Event::UnmapNotify(notify) = event {
        notify.window
    } else if let Event::MapNotify(notify) = event {
        notify.window
    } else if let Event::ReparentNotify(notify) = event {
        notify.window
    } else {
        return None;
    };
    Some((window, false))
}
