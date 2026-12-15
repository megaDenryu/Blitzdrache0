//! 誤りを画面の理由にするの、`blitz_editor_web_core`の誤りの型の読み替え。道具の登録と道具の種類の名前の失敗は、エディターを作る側の不変条件の破れであり、利用者が原因を取り除けないので、想定外の失敗として出す。
//! 要求の処理Errorは Web の要求を返す側の誤りであり、お知らせ欄へ届かないので、読み替えを書かない。

use blitz_editor_view::画面の理由;
use blitz_editor_web_core::{道具の登録Error, 道具の種類の名前の生成Error};

use super::誤りを画面の理由にする;

impl 誤りを画面の理由にする for 道具の登録Error {
    fn to画面の理由(&self) -> 画面の理由 {
        画面の理由::from想定外の失敗(self)
    }
}

impl 誤りを画面の理由にする for 道具の種類の名前の生成Error {
    fn to画面の理由(&self) -> 画面の理由 {
        画面の理由::from想定外の失敗(self)
    }
}
