//! XIM サーバとのやり取りに使う原子（ADR 0026・GitHub Issue #749）。

use x11rb::protocol::xproto::{Atom, ConnectionExt};
use x11rb::rust_connection::RustConnection;

use crate::ui_failure::UiFailure;

/// 長い伝言を置く属性の名前の数。伝言ごとに替える（Xlib と同じやり方。サーバが読む前に次の伝言を同じ属性へ足すと、
/// 読み分けがサーバの実装に依ってしまう・GitHub Issue #749）。
const OUTGOING_NAMES: usize = 32;

/// XIM の原子。サーバの一覧・接続の合図・伝言・伝言の続き・長い伝言を置く属性。
#[derive(Debug, Clone)]
pub(crate) struct XimAtoms {
    servers: Atom,
    xconnect: Atom,
    protocol: Atom,
    more: Atom,
    outgoing: Vec<Atom>,
}

impl XimAtoms {
    /// サーバから原子を受け取る。
    pub(crate) fn intern(connection: &RustConnection) -> Result<Self, UiFailure> {
        let atom = |name: &[u8]| -> Result<Atom, UiFailure> {
            Ok(connection.intern_atom(false, name)?.reply()?.atom)
        };
        // 属性の名前は、求めを先にまとめて送ってから答えを受ける（往復を 1 回分にする）。
        let cookies = (0..OUTGOING_NAMES)
            .map(|index| {
                connection.intern_atom(false, format!("_NENE_LEDGER_XIM_{index}").as_bytes())
            })
            .collect::<Result<Vec<_>, _>>()?;
        let outgoing = cookies
            .into_iter()
            .map(|cookie| Ok(cookie.reply()?.atom))
            .collect::<Result<Vec<Atom>, UiFailure>>()?;
        Ok(Self {
            servers: atom(b"XIM_SERVERS")?,
            xconnect: atom(b"_XIM_XCONNECT")?,
            protocol: atom(b"_XIM_PROTOCOL")?,
            more: atom(b"_XIM_MOREDATA")?,
            outgoing,
        })
    }

    /// root の属性 `XIM_SERVERS`（動いているサーバの名前の原子の並び）。
    pub(crate) const fn servers(&self) -> Atom {
        self.servers
    }

    /// 接続の合図 `_XIM_XCONNECT`。
    pub(crate) const fn xconnect(&self) -> Atom {
        self.xconnect
    }

    /// 伝言（の最後の切れ）`_XIM_PROTOCOL`。
    pub(crate) const fn protocol(&self) -> Atom {
        self.protocol
    }

    /// 伝言の続きがある切れ `_XIM_MOREDATA`。
    pub(crate) const fn more(&self) -> Atom {
        self.more
    }

    /// 20 バイトを超える `turn` 個目の伝言を置く、サーバの窓の属性の名前（順に使い回す）。
    pub(crate) fn outgoing(&self, turn: usize) -> Atom {
        self.outgoing
            .get(turn % OUTGOING_NAMES)
            .copied()
            .unwrap_or(x11rb::NONE)
    }
}
