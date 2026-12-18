//! @explain @external @see 押したキーの文字と物理位置と修飾キーから、取り消しとやり直しのキーかほかのキーの入力かを、メインのウインドウの egui_winit と同じ規則で読むことをテストする。
//! 参照: `_doc/設計/ネイティブ版エディターの使い方.md`「2.5 キーが効くとき」。
//! 参照: `_doc/設計/エンジンのAPI/blitz_displayのAPI.md`「3. 出来事と再描画の要求」

use crate::アプリのウインドウdef::受けたキーの種類;
use egui::Modifiers;
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};

struct 見本 {
    名前: &'static str,
    押したキー: Key,
    位置: KeyCode,
    修飾キー: Modifiers,
    期待: 受けたキーの種類,
}

fn 文字(文字: &str) -> Key {
    Key::Character(文字.into())
}

fn 見本を作る(名前: &'static str, 押したキー: Key, 位置: KeyCode, 修飾キー: Modifiers, 期待: 受けたキーの種類) -> 見本 {
    見本 {
        名前, 押したキー, 位置, 修飾キー, 期待
    }
}

// @explain @contract 文字で読めれば文字で、読めなければ(名前付きのキーと日本語の変換の文字)位置で読む。command があり alt が無いときだけ取り消しとやり直しになる。
fn 見本の表() -> Vec<見本> {
    use 受けたキーの種類::{ほかのキーの入力, 取り消しかやり直しのキー};
    vec![
        見本を作る("ctrlのzは取り消しかやり直し", 文字("z"), KeyCode::KeyZ, Modifiers::COMMAND, 取り消しかやり直しのキー),
        見本を作る("ctrlのZは取り消しかやり直し", 文字("Z"), KeyCode::KeyZ, Modifiers::COMMAND, 取り消しかやり直しのキー),
        見本を作る("ctrlのyは取り消しかやり直し", 文字("y"), KeyCode::KeyY, Modifiers::COMMAND, 取り消しかやり直しのキー),
        見本を作る("ctrlのYは取り消しかやり直し", 文字("Y"), KeyCode::KeyY, Modifiers::COMMAND, 取り消しかやり直しのキー),
        見本を作る("ctrlとshiftのZは取り消しかやり直し", 文字("Z"), KeyCode::KeyZ, Modifiers::COMMAND.plus(Modifiers::SHIFT), 取り消しかやり直しのキー),
        見本を作る("ctrlのないzはほかのキー", 文字("z"), KeyCode::KeyZ, Modifiers::NONE, ほかのキーの入力),
        見本を作る("altを伴うzはほかのキー", 文字("z"), KeyCode::KeyZ, Modifiers::COMMAND.plus(Modifiers::ALT), ほかのキーの入力),
        見本を作る("ctrlのsはほかのキー", 文字("s"), KeyCode::KeyS, Modifiers::COMMAND, ほかのキーの入力),
        見本を作る("ctrlのDeleteはほかのキー", Key::Named(NamedKey::Delete), KeyCode::Delete, Modifiers::COMMAND, ほかのキーの入力),
        見本を作る("文字を読めない名前付きキーは位置のzで取り消しかやり直し", Key::Named(NamedKey::Process), KeyCode::KeyZ, Modifiers::COMMAND, 取り消しかやり直しのキー),
        見本を作る("日本語の文字は位置のzで取り消しかやり直し", 文字("つ"), KeyCode::KeyZ, Modifiers::COMMAND, 取り消しかやり直しのキー),
        見本を作る("日本語の文字は位置のyで取り消しかやり直し", 文字("ん"), KeyCode::KeyY, Modifiers::COMMAND, 取り消しかやり直しのキー),
        見本を作る("文字のwは位置のzでなく文字で読みほかのキー", 文字("w"), KeyCode::KeyZ, Modifiers::COMMAND, ほかのキーの入力),
        見本を作る("文字のzは位置のwでなく文字で読み取り消しかやり直し", 文字("z"), KeyCode::KeyW, Modifiers::COMMAND, 取り消しかやり直しのキー),
    ]
}

#[test]
fn 取り消しとやり直しのキーは文字で読めれば文字で読めなければ位置で読みcommandがありaltが無いときだけ効く() {
    let 失敗: Vec<String> = 見本の表()
        .into_iter()
        .filter_map(|見本| {
            let 実際 = 受けたキーの種類::from押したキー(&見本.押したキー, &PhysicalKey::Code(見本.位置), 見本.修飾キー);
            (実際 != 見本.期待).then(|| format!("{}: 期待 {:?} に対して {:?}", 見本.名前, 見本.期待, 実際))
        })
        .collect();
    assert!(失敗.is_empty(), "取り消しとやり直しの読み方が見本と違う:\n{}", 失敗.join("\n"));
}
