//! XIM サーバ 1 つとのつながり（ADR 0026・GitHub Issue #749）。

use x11rb::protocol::xproto::Window;

use crate::xim_client::XimClient;
use crate::xim_effect::XimEffect;
use crate::xim_message;

/// 溜める伝言の上限（バイト）。XIM の伝言の長さは 16 ビットの 4 バイト単位なので、1 つは 256 KiB に収まる。
pub(crate) const MESSAGE_LIMIT: usize = 1_048_576;

/// XIM サーバ 1 つとのつながり。こちらの通信用の窓・相手の窓・クライアントの状態・切れて届く伝言の溜め。
#[derive(Debug)]
pub(crate) struct XimLink {
    own: Window,
    /// サーバの名前の持ち主の窓（接続の合図を送った相手）。
    owner: Window,
    /// 伝言を送る相手。接続の合図の答えが届くまでは `None`。
    peer: Option<Window>,
    client: XimClient,
    partial: Vec<u8>,
}

impl XimLink {
    /// こちらの窓 `own` から、持ち主 `owner` に接続の合図を送ったところ。
    pub(crate) const fn new(own: Window, owner: Window, client: XimClient) -> Self {
        Self {
            own,
            owner,
            peer: None,
            client,
            partial: Vec::new(),
        }
    }

    /// こちらの通信用の窓。
    pub(crate) const fn own(&self) -> Window {
        self.own
    }

    /// 伝言を送る相手の窓。
    pub(crate) const fn peer(&self) -> Option<Window> {
        self.peer
    }

    /// 接続の合図の答えが届いた。相手の窓は `peer`。
    pub(crate) const fn accept(&mut self, peer: Window) {
        self.peer = Some(peer);
    }

    /// サーバの名前の持ち主の窓。
    pub(crate) const fn owner(&self) -> Window {
        self.owner
    }

    /// `window` はサーバの窓か（持ち主か、伝言を送る相手）。
    pub(crate) fn is_server(&self, window: Window) -> bool {
        window == self.owner || self.peer == Some(window)
    }

    /// クライアントの状態。
    pub(crate) const fn client(&mut self) -> &mut XimClient {
        &mut self.client
    }

    /// 伝言の続きがある切れを溜める。終わりの来ない続きを溜め続けないように、上限を超えたら捨てて溜め直す。
    pub(crate) fn push(&mut self, part: &[u8]) {
        if self.partial.len().saturating_add(part.len()) > MESSAGE_LIMIT {
            self.partial.clear();
        }
        self.partial.extend_from_slice(part);
    }

    /// 最後の切れ `part` を足して、溜めた伝言を受ける。
    pub(crate) fn finish(&mut self, part: &[u8]) -> Vec<XimEffect> {
        self.push(part);
        let bytes = core::mem::take(&mut self.partial);
        self.receive(&bytes)
    }

    /// `bytes` に並んだ伝言を順に受ける。頭の長さで切り、後ろの詰め物（0）は捨てる。
    fn receive(&mut self, bytes: &[u8]) -> Vec<XimEffect> {
        let mut effects = Vec::new();
        let mut rest = bytes;
        while rest.first().is_some_and(|major| *major != 0) {
            let length = xim_message::length_of(rest)
                .unwrap_or(rest.len())
                .min(rest.len());
            let (message, tail) = rest.split_at(length);
            effects.extend(self.client.receive(message));
            rest = tail;
        }
        effects
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xim_message::opcode;

    #[test]
    fn messages_are_split_by_their_headers_and_zero_padding_is_dropped() {
        let mut link = XimLink::new(1, 2, XimClient::new(3, b"C"));
        assert!(link.is_server(2));
        assert!(!link.is_server(9));
        link.accept(9);
        assert!(link.is_server(9));
        assert_eq!((link.own(), link.peer()), (1, Some(9)));
        link.client().take_outgoing();
        // 接続の答えと、続けて届いた失敗の知らせ（段を進めた後の失敗で失う）。
        let mut bytes = vec![opcode::CONNECT_REPLY, 0, 1, 0, 1, 0, 0, 0];
        bytes.extend_from_slice(&[0; 12]);
        assert!(link.finish(&bytes).is_empty());
        assert_eq!(link.client().take_outgoing().len(), 1);
        // 2 つの切れに分かれた伝言。
        link.push(&[opcode::ERROR, 0]);
        assert!(!link.client().is_lost());
        link.finish(&[0, 0]);
        assert!(link.client().is_lost());
    }

    #[test]
    fn two_messages_in_one_buffer_are_both_received() {
        let mut link = XimLink::new(1, 2, XimClient::new(3, b"C"));
        link.client().take_outgoing();
        // 接続の答え（本体 4 バイト）と、すぐ後ろに続く失敗の知らせ、その後ろの詰め物。
        let bytes = [
            opcode::CONNECT_REPLY,
            0,
            1,
            0,
            1,
            0,
            0,
            0,
            opcode::ERROR,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ];
        link.finish(&bytes);
        assert_eq!(link.client().take_outgoing().len(), 1);
        assert!(link.client().is_lost());
    }

    #[test]
    fn an_endless_continuation_is_not_kept() {
        let mut link = XimLink::new(1, 2, XimClient::new(3, b"C"));
        let part = [1_u8; 20];
        for _ in 0..(MESSAGE_LIMIT / part.len()).saturating_add(8) {
            link.push(&part);
        }
        assert!(link.partial.len() <= MESSAGE_LIMIT);
    }
}
