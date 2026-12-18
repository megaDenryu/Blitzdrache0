//! @explain 検収(フレームダンプ・読み戻した画像の照合・XPBDの並列方式の計測)の指定の引数の解析で返す型付きエラー。
//! `フレームダンプ不正`は、`--dump-frame`と`--dump-hdr-frame`のどちらだったかを中身が名指しする。

use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum 検収の指定の解析Error {
    #[error("フレームダンプの引数が不正だった: {0}")]
    フレームダンプ不正(String),
    #[error("--indirect-probe引数が不正だった: {0}")]
    遠方環境の検収条件不正(String),
    #[error("--auto-exposure-probe引数が不正だった: {0}")]
    自動露出の探り色不正(String),
    #[error("--report-sky-pixel引数が不正だった: {0}")]
    空の代表画素不正(String),
    #[error("局所可視性補正の検収の指定が不正だった: {0}")]
    局所可視性の検収指定不正(String),
    #[error("XPBDの並列方式の計測の引数が不正だった: {0}")]
    XPBD並列方式計測の指定不正(String),
}
