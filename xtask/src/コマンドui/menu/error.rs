//! @explain メニューの対話操作が失敗したことを表す型付きエラー。端末の生モード制御とキー入力読み取りは
//! すべてOSの入出力を経由するため、破れうる前提は「端末の制御に失敗した」の1選択肢しか無い。

#[derive(Debug)]
pub(crate) enum メニューの端末制御Error {
    端末制御に失敗(std::io::Error),
}

impl std::fmt::Display for メニューの端末制御Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::端末制御に失敗(誤り) => write!(f, "端末の制御に失敗した: {誤り}"),
        }
    }
}

impl std::error::Error for メニューの端末制御Error {}

impl From<std::io::Error> for メニューの端末制御Error {
    fn from(誤り: std::io::Error) -> Self {
        Self::端末制御に失敗(誤り)
    }
}
