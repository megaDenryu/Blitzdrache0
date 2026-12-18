//! @explain @contract アセット実行時形式の読み書きで返す失敗型。出どころの段(共通ヘッダー・バイト列・シーン内容・カタログ内容)ごとの型を包み、公開の入口が返す。
//! 段ごとの関数は、自分の出どころの型だけを返す。

use super::scene::シーン内容の読み書きError;
use super::カタログ内容の読み書きerror::カタログ内容の読み書きError;
use super::チャンク目録の実行時形式の読み書きerror::チャンク目録の実行時形式の読み書きError;
use super::バイト列の読み書きerror::バイト列の読み書きError;
use super::共通ヘッダーの読み書きerror::共通ヘッダーの読み書きError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum アセットの実行時形式の読み書きError {
    #[error(transparent)]
    ヘッダー(#[from] 共通ヘッダーの読み書きError),
    #[error(transparent)]
    バイト列(#[from] バイト列の読み書きError),
    #[error(transparent)]
    シーン内容(#[from] シーン内容の読み書きError),
    #[error(transparent)]
    カタログ内容(#[from] カタログ内容の読み書きError),
    #[error("チャンク目録の内容が不正だった: {0}")]
    チャンク目録不正(#[from] チャンク目録の実行時形式の読み書きError),
}
