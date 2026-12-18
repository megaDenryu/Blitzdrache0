//! @explain @contract 入力欄: ファイルを選ぶ画面の2つの文字の入力欄(名前の欄と新しいフォルダーの名前の欄)に入っている文字と、利用者が最後に入力した欄を持つ。
//! 文字を書き換えるのはこの型のメソッドだけであり、画面を開いている型は、欄が変わったときの上書きの確認の取り消しを、メソッドを呼ぶ所で行う。

use super::最後に入力した欄kind::最後に入力した欄Kind;

#[derive(Debug, Default)]
pub(super) struct 入力欄 {
    名前: String,
    新しいフォルダーの名前: String,
    最後に入力した欄: 最後に入力した欄Kind,
}

impl 入力欄 {
    pub(super) fn 名前(&self) -> &str {
        &self.名前
    }

    pub(super) fn 新しいフォルダーの名前(&self) -> &str {
        &self.新しいフォルダーの名前
    }

    pub(super) fn 名前を打つ(&mut self, 名前: String) {
        self.名前 = 名前;
        self.最後に入力した欄 = 最後に入力した欄Kind::名前の欄;
    }

    pub(super) fn 新しいフォルダーの名前を打つ(&mut self, 名前: String) {
        self.新しいフォルダーの名前 = 名前;
        self.最後に入力した欄 = 最後に入力した欄Kind::新しいフォルダーの名前の欄;
    }

    /// @explain 木で選んだファイルの名前を、名前の欄へ入れる。最後に入力した欄は替えない。
    pub(super) fn 名前を入れる(&mut self, 名前: String) {
        self.名前 = 名前;
    }

    pub(super) fn 新しいフォルダーの名前を空にする(&mut self) {
        self.新しいフォルダーの名前.clear();
    }

    /// @explain ボタンか木の行を押した。最後に入力した欄を、どちらでもない状態へ戻す。
    pub(super) fn 最後に入力した欄を戻す(&mut self) {
        self.最後に入力した欄 = 最後に入力した欄Kind::どちらでもない;
    }

    /// @explain 最後に入力した欄が、新しいフォルダーの名前の欄か。Enter をこの欄の Enter として扱うかを決める。
    pub(super) fn 最後に入力したのは新しいフォルダーの名前の欄か(&self) -> bool {
        self.最後に入力した欄 == 最後に入力した欄Kind::新しいフォルダーの名前の欄
    }
}
