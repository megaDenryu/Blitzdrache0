//! キーの名前: 台本に書くキーの名前と、winit のキーの対応。名前は winit の `KeyCode` の名前と同じにし、ゲームとカメラが読むキーだけを受け付ける。
//! 受け付けるキーの一覧は、親のファイルの `台本の文の書き方` と同じである。キーを足すときは、両方を同じ変更で書き換える。

use winit::keyboard::KeyCode;

/// 台本に書いたキーの名前を winit のキーにする。受け付けないキーの名前なら `None` を返す。
pub(super) fn findキー(名前: &str) -> Option<KeyCode> {
    let キー = match 名前 {
        "Enter" => KeyCode::Enter,
        "Escape" => KeyCode::Escape,
        "Space" => KeyCode::Space,
        "ArrowUp" => KeyCode::ArrowUp,
        "ArrowDown" => KeyCode::ArrowDown,
        "ArrowLeft" => KeyCode::ArrowLeft,
        "ArrowRight" => KeyCode::ArrowRight,
        "ShiftLeft" => KeyCode::ShiftLeft,
        "F4" => KeyCode::F4,
        "F5" => KeyCode::F5,
        "F6" => KeyCode::F6,
        "F7" => KeyCode::F7,
        "F8" => KeyCode::F8,
        "KeyW" => KeyCode::KeyW,
        "KeyA" => KeyCode::KeyA,
        "KeyS" => KeyCode::KeyS,
        "KeyD" => KeyCode::KeyD,
        "KeyQ" => KeyCode::KeyQ,
        "KeyE" => KeyCode::KeyE,
        _ => return None,
    };
    Some(キー)
}
