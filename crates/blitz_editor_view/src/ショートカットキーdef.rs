//! @explain @purpose @contract @external ショートカットキー: エディターの操作を求めるキーの組み合わせ(修飾キーと押すキー)とその読み方と、1つの操作が持つショートカットキーの組。egui のキーの出来事に当たるかと、メニューと説明に添える表記を答える。
//!
//! 修飾キーは完全に一致したときだけ当てる(K3)。Ctrl+Shift+S を Ctrl+S の保存と取り違えず、定義の無い組み合わせ(Ctrl+Shift+N など)に何も当てないためである。Ctrl は macOS では Command に当たる(egui の `matches_exact`)。
//! 数字キーはキーボードの上の位置(物理キー)で読む(K4)。日本語の入力を有効にしたままでも、配列が違っても、同じ位置のキーで選ぶためである。文字のキー(S・Z・F・[ など)は、押したキーが出す文字で読む。
//! Alt+F4 は OS がウインドウの閉じる要求へ変えて届けるため、照合せず表記だけに使う。照合すると、閉じる要求と二重に終了の手順が走る。

use blitz_design::{MValueObject, M不変Data};
use egui::{Key, Modifiers};

/// @explain キーの読み方とは、ショートカットキーを egui のキーの出来事と照合するとき、どのキーの値と比べるか、照合しないかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum キーの読み方 {
    /// @explain 押したキーが出す文字(論理キー)で読む。
    文字で読む,
    /// @explain キーボードの上の位置(物理キー)で読む。egui が位置を知らせなかった出来事は文字で読む。
    位置で読む,
    /// @explain 照合しない。OS が受け持つ組み合わせであり、表記だけに使う。
    OSが受け持つ,
}

impl M不変Data for キーの読み方 {}
impl MValueObject for キーの読み方 {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ショートカットキー {
    修飾キー: Modifiers,
    押すキー: Key,
    読み方: キーの読み方,
}

impl M不変Data for ショートカットキー {}
impl MValueObject for ショートカットキー {}

impl ショートカットキー {
    pub const fn new(修飾キー: Modifiers, 押すキー: Key, 読み方: キーの読み方) -> Self {
        Self { 修飾キー, 押すキー, 読み方 }
    }

    /// @explain @contract egui の出来事が、このキーの押し下げ(押し続けたときの繰り返しを含む)か。修飾キーは完全に一致したときだけ当たる。OS が受け持つキーには当たらない。
    pub fn 出来事に当たるか(&self, 出来事: &egui::Event) -> bool {
        let egui::Event::Key {
            key: 押したキー,
            physical_key: 押したキーの位置,
            modifiers: 押していた修飾キー,
            pressed: true,
            ..
        } = 出来事
        else {
            return false;
        };
        let 比べるキー = match self.読み方 {
            キーの読み方::文字で読む => *押したキー,
            キーの読み方::位置で読む => 押したキーの位置.unwrap_or(*押したキー),
            キーの読み方::OSが受け持つ => return false,
        };
        比べるキー == self.押すキー && 押していた修飾キー.matches_exact(self.修飾キー)
    }

    /// @explain Ctrl(macOS では Command)を伴うか。伴うショートカットは、文字か数を打っている最中でも効く。
    pub fn ctrlを伴うか(&self) -> bool {
        self.修飾キー.command || self.修飾キー.ctrl
    }

    /// @explain メニューと説明に添える表記(「Ctrl+Shift+S」「Delete」「[」など)。
    pub fn 表記(&self) -> String {
        let 修飾キーの表記 = [(self.ctrlを伴うか(), "Ctrl+"), (self.修飾キー.shift, "Shift+"), (self.修飾キー.alt, "Alt+")];
        let mut 表記: String = 修飾キーの表記.iter().filter(|(押すか, _)| *押すか).map(|(_, 文字)| *文字).collect();
        表記.push_str(match self.押すキー {
            Key::Escape => "Esc",
            _ => self.押すキー.symbol_or_name(),
        });
        表記
    }
}

/// @explain ショートカットの組とは、1つの操作が持つショートカットキーの並びのことであり、無いか、1つか、2つ(やり直すの Ctrl+Y と Ctrl+Shift+Z)である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ショートカットの組 {
    /// @explain ショートカットキーを持たない。メニューかボタンからだけ求める。
    無い,
    一つ(ショートカットキー),
    /// @explain ショートカットキーを2つ持つ。表記は1つめを先に出す。
    二つ(ショートカットキー, ショートカットキー),
}

impl M不変Data for ショートカットの組 {}
impl MValueObject for ショートカットの組 {}

impl ショートカットの組 {
    /// @explain ショートカットキーを、表記に出す順に並べる。
    pub fn iterショートカットキー(self) -> impl Iterator<Item = ショートカットキー> {
        let キー配列 = match self {
            Self::無い => [None, None],
            Self::一つ(キー) => [Some(キー), None],
            Self::二つ(一つめ, 二つめ) => [Some(一つめ), Some(二つめ)],
        };
        キー配列.into_iter().flatten()
    }
}
