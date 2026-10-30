// 依存をblitz_fileとlogだけに保つため、DisplayとErrorを手書きにする。
/// ログの保存先または書き込みを用意できなかった理由。
#[derive(Debug)]
pub enum ログの書き込みError {
    /// OSの状態保存先が分からない。
    保存先(blitz_file::ルートの生成Error),
    /// コンポジションルートから保存先がまだ渡されていない。
    保存先が未設定,
    /// ファイル名がパスの規則を満たさない。
    名前(blitz_file::名前の生成Error),
    /// 時計が1970年より前を指している。
    時計(std::time::SystemTimeError),
    /// ファイルシステムが操作に失敗した。
    入出力(std::io::Error),
    /// 衝突を避けるための連番を使い切った。
    名前の連番を使い切った,
}

impl std::fmt::Display for ログの書き込みError {
    fn fmt(&self, 書き先: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::保存先(理由) => write!(書き先, "ログの保存先を決められない: {理由}"),
            Self::保存先が未設定 => 書き先.write_str("ログの保存先がまだ渡されていない"),
            Self::名前(理由) => write!(書き先, "ログの名前を作れない: {理由}"),
            Self::時計(理由) => write!(書き先, "時計が1970年より前を指している: {理由}"),
            Self::入出力(理由) => write!(書き先, "ログのファイルを読み書きできない: {理由}"),
            Self::名前の連番を使い切った => 書き先.write_str("ログの名前の連番を使い切った"),
        }
    }
}

impl std::error::Error for ログの書き込みError {}

impl From<std::io::Error> for ログの書き込みError {
    fn from(理由: std::io::Error) -> Self {
        Self::入出力(理由)
    }
}

impl From<blitz_file::名前の生成Error> for ログの書き込みError {
    fn from(理由: blitz_file::名前の生成Error) -> Self {
        Self::名前(理由)
    }
}
