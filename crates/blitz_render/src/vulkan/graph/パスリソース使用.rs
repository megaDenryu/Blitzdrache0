//! @explain @purpose パス宣言からクロージャを取り除いた、バリア導出専用の軽量ビュー。
//! バリア導出関数を副作用なしにするために分離する（GPU命令をコマンドバッファへ積むクロージャは比較・複製できないため）。

use super::handle::{バッファハンドル, 画像ハンドル};
use super::pass::パス宣言;
use super::usage::{バッファ用途, 画像用途};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct パスリソース使用<'a> {
    pub(crate) 名前: &'static str,
    pub(crate) 読み画像: &'a [(画像ハンドル, 画像用途)],
    pub(crate) 書き画像: &'a [(画像ハンドル, 画像用途)],
    pub(crate) 読みバッファ: &'a [(バッファハンドル, バッファ用途)],
    pub(crate) 書きバッファ: &'a [(バッファハンドル, バッファ用途)],
}

impl<'a> From<&'a パス宣言<'_>> for パスリソース使用<'a> {
    fn from(パス: &'a パス宣言<'_>) -> Self {
        Self {
            名前: パス.名前,
            読み画像: &パス.読み画像,
            書き画像: &パス.書き画像,
            読みバッファ: &パス.読みバッファ,
            書きバッファ: &パス.書きバッファ,
        }
    }
}
