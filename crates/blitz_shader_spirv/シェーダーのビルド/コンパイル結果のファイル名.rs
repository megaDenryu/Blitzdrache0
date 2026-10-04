//! 出力の名前は埋め込みシェーダーの対応表だけが宣言する。

#[derive(Clone, Copy)]
pub(super) struct コンパイル結果のファイル名(&'static str);

impl コンパイル結果のファイル名 {
    pub(super) const fn 生成する(名前: &'static str) -> Self {
        Self(名前)
    }

    pub(super) fn ファイル名を文字列で取り出す(&self) -> &'static str {
        self.0
    }
}
