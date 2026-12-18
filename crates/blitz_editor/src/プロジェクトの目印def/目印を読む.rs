//! @explain 目印のファイルの中身をバイト列として読む境界。目印が無いことと、読めないことを分けて返す。

use super::プロジェクトの目印のパスの宣言::プロジェクトの目印のパス;
use super::目印のreadError;

pub(super) fn try_read(パス: &プロジェクトの目印のパス) -> Result<Vec<u8>, 目印のreadError> {
    パス.目印().try_readバイト列().map_err(|理由| match 理由.kind() {
        std::io::ErrorKind::NotFound => 目印のreadError::目印が無い,
        _ => 目印のreadError::ファイルを読めない(理由),
    })
}
