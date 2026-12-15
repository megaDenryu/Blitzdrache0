//! 誤りを画面の理由にするの、`blitz_scene_conversion` の誤りの型の読み替え。描画入力の変換の失敗は、モデルの表示を作るエディターの側の不変条件の破れかレンダラーの素材の拒否であり、利用者が原因を取り除けないので、想定外の失敗として出す。変換の詳しい失敗は、詳しい内容(ログとコピー)に残す。

use blitz_editor_view::画面の理由;
use blitz_scene_conversion::描画入力の変換Error;

use super::誤りを画面の理由にする;

impl 誤りを画面の理由にする for 描画入力の変換Error {
    fn to画面の理由(&self) -> 画面の理由 {
        画面の理由::from想定外の失敗(self)
    }
}
