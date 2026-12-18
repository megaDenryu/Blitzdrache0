//! @explain @purpose フレームダンプの書き出し先: `--dump-frame` などの基準名が入っているディレクトリを根にした書き出すファイルの宣言と、ファイルの名前の頭の組。
//!
//! 起動引数の基準名は拡張子を持たないファイルの名前の頭であり、書き出す側は画像の別ごとに拡張子を足したファイルと寸法のファイルへ書く。
//! 宣言のルート(基準名が入っているディレクトリ)が決まるのは起動引数を読む1回だけであり、作業ディレクトリへの依存もここで閉じる。
//! 段差の走査・差し替え前・先行フレームの絵は、名前の頭へ接尾辞を足した書き出し先へ書き、同じ実行の複数枚を検収側が同じ読み手で読めるようにする。

use std::fmt;

use blitz_file::{ルートの生成Error, 名前の生成Error, 絶対ファイルパス};

blitz_file::パスの木! {
    /// @explain フレームダンプの基準名が入っているディレクトリの中の、書き出すファイル。鍵はファイルの名前の頭である。
    pub(crate) フレームダンプのパス {
        /// @explain 提示画像(RGBA8連結)。
        提示画像(フレームダンプの名前の頭): ファイルの雛形 = "{}.raw",
        /// @explain 明るさの圧縮前の高ダイナミックレンジ中間画像(RGBA単精度リトルエンディアン連結)。
        圧縮前のhdr画像(フレームダンプの名前の頭): ファイルの雛形 = "{}.hdr32",
        /// @explain 最終深度(単精度リトルエンディアン連結)。
        最終深度(フレームダンプの名前の頭): ファイルの雛形 = "{}.depth32",
        寸法(フレームダンプの名前の頭): ファイルの雛形 = "{}.size",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct フレームダンプの名前の頭(String);

impl fmt::Display for フレームダンプの名前の頭 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        フォーマッタ.write_str(&self.0)
    }
}

#[derive(Debug, Clone)]
pub(crate) struct フレームダンプの書き出し先 {
    パス: フレームダンプのパス,
    名前の頭: フレームダンプの名前の頭,
}

impl フレームダンプの書き出し先 {
    pub(crate) fn try_from起動引数(基準名: &str) -> Result<Self, ルートの生成Error> {
        let 基準 = 絶対ファイルパス::try_from起動引数(基準名)?;
        Ok(Self {
            パス: フレームダンプのパス::ルートから組み立てる(基準.親のディレクトリ()),
            名前の頭: フレームダンプの名前の頭(基準.名前の表記()),
        })
    }

    pub(crate) fn 接尾辞を足した書き出し先(&self, 後置き: &str) -> Self {
        Self {
            パス: self.パス.clone(),
            名前の頭: フレームダンプの名前の頭(format!("{}{後置き}", self.名前の頭)),
        }
    }

    /// @explain @contract 提示画像のファイル。名前の頭がファイル名の規則を破れば作れない理由を返す。
    pub(crate) fn try_提示画像(&self) -> Result<絶対ファイルパス, 名前の生成Error> {
        self.パス.提示画像(&self.名前の頭)
    }

    pub(crate) fn try_圧縮前のhdr画像(&self) -> Result<絶対ファイルパス, 名前の生成Error> {
        self.パス.圧縮前のhdr画像(&self.名前の頭)
    }

    pub(crate) fn try_最終深度(&self) -> Result<絶対ファイルパス, 名前の生成Error> {
        self.パス.最終深度(&self.名前の頭)
    }

    pub(crate) fn try_寸法(&self) -> Result<絶対ファイルパス, 名前の生成Error> {
        self.パス.寸法(&self.名前の頭)
    }
}
