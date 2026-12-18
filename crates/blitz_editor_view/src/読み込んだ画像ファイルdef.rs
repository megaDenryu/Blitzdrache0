//! @purpose @see 読み込んだ画像ファイル: 画像を取り込むパネルの「取り込む」で、利用者が選んで層6が読んだ画像のファイルの中身。
//! 層6が `ファイルの選び方` で読んだ値を、層4の約束 `ファイルを映すパネルの値::apply読み込んだ画像ファイル` へ渡し、パネルが復号して画像を足すコマンドにする。名前とバイト列は組で意味を持つため、2つの引数に分けず1つの値で運ぶ。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断12と U8 の節。

use blitz_design::{MValueObject, M不変Data};

/// @explain 読み込んだ画像ファイルとは、利用者が選んだ画像のファイルの、拡張子を除いた名前と、符号化したバイト列の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 読み込んだ画像ファイル {
    名前: String,
    バイト列: Vec<u8>,
}

impl M不変Data for 読み込んだ画像ファイル {}
impl MValueObject for 読み込んだ画像ファイル {}

impl 読み込んだ画像ファイル {
    /// @explain 拡張子を除いた名前と、符号化したバイト列から作る。
    pub fn from名前とバイト列(名前: String, バイト列: Vec<u8>) -> Self {
        Self { 名前, バイト列 }
    }

    /// @explain 拡張子を除いた名前。
    pub fn 名前(&self) -> &str {
        &self.名前
    }

    /// @explain 符号化したバイト列。
    pub fn バイト列(&self) -> &[u8] {
        &self.バイト列
    }
}
