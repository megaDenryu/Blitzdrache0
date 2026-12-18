//! @explain @contract @purpose ファイル名の雛形: 鍵を1つ受けてファイル名を作る型(`"{}.blitzasset"` の形)。鍵を入れる `{}` をちょうど1つ持ち、その前後は区切り文字を含まない。
//!
//! 鍵を入れたファイル名をファイル名の規則で検査し直すのは、鍵(安定IDなど)が実行時に決まる値であり、斜線や `..` を含みうるためである。

use std::fmt;

use super::ファイル名def::ファイル名;
use super::名前の字の検査;
use super::名前を作れない理由def::名前の生成Error;

/// @explain 鍵を1つ入れてファイル名を作る雛形。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ファイル名の雛形 {
    前置き: &'static str, // 鍵より前の字
    後置き: &'static str, // 鍵より後の字
}

impl ファイル名の雛形 {
    /// @explain @contract @purpose 定数の雛形から作る。雛形が規則を破ると、定数式の中ではコンパイルが止まる。
    ///
    /// 注意: 破れたときに `panic!` へ落ちるのは、このメソッドがコンパイル時の定数にしか使われず、破れが到達したらプログラムのバグだからである。
    pub const fn new(雛形: &'static str) -> Self {
        let Some(位置) = 名前の字の検査::鍵の位置(雛形) else {
            panic!("{}", 名前の生成Error::雛形の鍵の位置が一つでない.説明());
        };
        let (前置き, 鍵と後置き) = 雛形.split_at(位置);
        let (_, 後置き) = 鍵と後置き.split_at(2);
        if 名前の字の検査::鍵の位置(後置き).is_some() {
            panic!("{}", 名前の生成Error::雛形の鍵の位置が一つでない.説明());
        }
        if 名前の字の検査::区切り文字を含むか(前置き.as_bytes()) || 名前の字の検査::区切り文字を含むか(後置き.as_bytes()) {
            panic!("{}", 名前の生成Error::区切り文字を含む.説明());
        }
        Self { 前置き, 後置き }
    }

    /// @explain @purpose 鍵より後の字。ベイク済みファイルの名前がこの雛形から作られたかを定数式の中で確認する検収が読む。
    pub const fn 後置き(self) -> &'static str {
        self.後置き
    }

    /// @explain @contract 鍵を入れたファイル名。鍵の表記が入ったファイル名がファイル名の規則を破れば、作れない理由を返す。
    pub fn try_鍵を入れる(&self, 鍵: &impl fmt::Display) -> Result<ファイル名, 名前の生成Error> {
        ファイル名::try_new(format!("{}{鍵}{}", self.前置き, self.後置き))
    }
}

impl fmt::Display for ファイル名の雛形 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(フォーマッタ, "{}{{}}{}", self.前置き, self.後置き)
    }
}
