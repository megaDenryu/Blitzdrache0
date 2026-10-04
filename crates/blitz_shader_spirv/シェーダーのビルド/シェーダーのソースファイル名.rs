//! 入力の名前を、コンパイル結果の名前と区別する。

#[derive(Clone, Copy)]
pub(super) struct シェーダーのソースファイル名(&'static str);

impl シェーダーのソースファイル名 {
    pub(super) const fn 生成する(名前: &'static str) -> Self {
        Self(名前)
    }

    pub(super) fn ファイル名を文字列で取り出す(&self) -> &'static str {
        self.0
    }
}
