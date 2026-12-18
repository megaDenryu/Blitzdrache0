pub(crate) const 受け取るログの場所の接頭辞: &str = "blitz_";

/// @explain logのtargetを表し、改行を置換した出力元の名前。
#[derive(Clone)]
pub struct ログを出した場所(String);

impl ログを出した場所 {
    /// @explain 外部のtargetの文字列から作り、1件を複数行へ分ける文字を置換する。
    pub fn from文字列(場所: &str) -> Self {
        Self(場所.replace('\r', "\\r").replace('\n', "\\n").replace('\u{0085}', "\\u0085").replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029"))
    }

    pub(crate) fn 文字列(&self) -> &str {
        &self.0
    }
}
