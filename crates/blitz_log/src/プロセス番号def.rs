/// @external OSが起動ごとに割り当てる0以外の番号。
#[derive(Clone, Copy)]
pub struct プロセス番号(u32);

impl プロセス番号 {
    /// @contract OSの値を受け取る。0はOSのプロセス番号の契約に反する。
    pub fn from_osの値(値: u32) -> Self {
        assert!(値 != 0, "OSが返すプロセス番号は0ではない");
        Self(値)
    }

    pub(crate) fn parse文字列(文字列: &str) -> Option<Self> {
        let 値 = 文字列.parse::<u32>().ok()?;
        (値 != 0 && 値.to_string() == 文字列).then_some(Self(値))
    }
}

impl std::fmt::Display for プロセス番号 {
    fn fmt(&self, 書き先: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(書き先, "{}", self.0)
    }
}
