//! @explain @purpose `blitz_scene_conversion` の誤りの型の読み替え。描画入力の変換の失敗は、モデルの表示を作るエディターの側の不変条件の破れかレンダラーの素材の拒否であり、利用者が原因を取り除けないので、想定外の失敗として出す。変換の詳しい失敗は、詳しい内容(ログとコピー)に残す。

use blitz_editor_view::{画面に出す理由, 画面の案内};
use blitz_scene_conversion::描画入力の変換Error;

use super::モデル編集の案内の持ち主;

impl 画面に出す理由<モデル編集の案内の持ち主> for 描画入力の変換Error {
    fn 画面への案内(&self) -> 画面の案内 {
        画面の案内::想定外の失敗()
    }
}
