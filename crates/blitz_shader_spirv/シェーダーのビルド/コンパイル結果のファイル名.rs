//! @contract 出力の名前は埋め込みシェーダーの対応表だけが宣言する。

use blitz_file::ファイル名;

pub(super) struct コンパイル結果のファイル名(ファイル名);

impl コンパイル結果のファイル名 {
    /// @contract 対応表の定数から作る。名前がファイル名の規則を破ると、対応表を展開した定数の評価でコンパイルが止まる。
    pub(super) const fn new(名前: &'static str) -> Self {
        Self(ファイル名::new(名前))
    }

    pub(super) fn ファイル名(&self) -> &ファイル名 {
        &self.0
    }
}
