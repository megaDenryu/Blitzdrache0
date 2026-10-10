//! 剛体のモジュール群の中で単精度の3つ組を宣言していないかの検査(剛体の状態と接触の判断5の機械強制)。
//! 力学の量は座標系と単位を持つ型で持ち、生の3つ組へ戻すのはGPUのバイト列化の1箇所だけである。剛体のモジュール群
//! (`blitz_sim` の `剛体の状態と作用`・`剛体のxpbd`・`contact` の各モジュールの根のファイルとその子のディレクトリ)に3つ組の宣言が現れたら、
//! 型を経ずに生値を運ぶ経路が入ったことになる。根のファイル(`contact.rs`)も見るのは、子のディレクトリの`mod.rs`が担っていた宣言が根のファイルへ移ったためである。
//! クレートの名前まで見るのは、`contact` という名前のディレクトリが他のクレートに現れても巻き添えにしないためである。
//! 注意: 検出パターンの文字列をこのファイルに連続して書くと自分自身を違反として検出するため、分割リテラルの連結で回避する。

use std::path::Path;

use super::source_lexing::コードだけの行一覧;
use super::violation::違反;

const 対象クレート: &str = "blitz_sim";
const 対象モジュール一覧: [&str; 3] = ["剛体の状態と作用", "剛体のxpbd", "contact"];
const 三つ組の文字列: &str = concat!("[f32", "; 3]");

// パスの部品の拡張子を除いた名前が対象のモジュールの名前と同じなら、そのモジュールの根のファイルか子のディレクトリである。
fn 剛体のモジュール群か(パス: &Path) -> bool {
    let 部品一覧: Vec<&std::ffi::OsStr> = パス.components().map(|部品| 部品.as_os_str()).collect();
    let 対象のモジュールか = |部品: &&std::ffi::OsStr| Path::new(部品).file_stem().is_some_and(|名前| 対象モジュール一覧.iter().any(|対象| 名前 == std::ffi::OsStr::new(対象)));
    部品一覧.iter().any(|部品| *部品 == 対象クレート) && 部品一覧.iter().any(対象のモジュールか)
}

pub fn 剛体の単精度3つ組宣言を検査する(パス: &Path, 内容: &str) -> Vec<違反> {
    if !剛体のモジュール群か(パス) {
        return Vec::new();
    }
    コードだけの行一覧(内容)
        .iter()
        .enumerate()
        .filter(|(_, 行)| 行.contains(三つ組の文字列))
        .map(|(添字, _)| 違反::行単位(パス.to_path_buf(), 添字 + 1, "剛体のモジュール群で単精度の3つ組を宣言している(座標系と単位を持つ型で持つ)".to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 剛体のモジュール群の3つ組だけを違反にする() {
        let 原文 = concat!("let 成分: [f32", "; 3] = [0.0; 3];\n");
        assert_eq!(剛体の単精度3つ組宣言を検査する(Path::new("crates/blitz_sim/src/剛体のxpbd/predictor.rs"), 原文).len(), 1);
        assert_eq!(剛体の単精度3つ組宣言を検査する(Path::new("crates/blitz_sim/src/contact/非貫通.rs"), 原文).len(), 1);
        assert_eq!(剛体の単精度3つ組宣言を検査する(Path::new("crates/blitz_sim/src/剛体の状態と作用.rs"), 原文).len(), 1);
        assert!(剛体の単精度3つ組宣言を検査する(Path::new("crates/blitz_sim/src/gpuレイアウト/rigid.rs"), 原文).is_empty());
        assert!(剛体の単精度3つ組宣言を検査する(Path::new("crates/blitz_collision/src/高さ場/contact/cell.rs"), 原文).is_empty());
        assert!(剛体の単精度3つ組宣言を検査する(Path::new("crates/blitz_sim/src/剛体の状態と作用/body.rs"), "let 位置 = 位置::生成する(x, y, z);\n").is_empty());
    }

    #[test]
    fn コメントの中の文字列は数えない() {
        let 原文 = concat!("// [f32", "; 3] は使わない\nlet a = 1;\n");
        assert!(剛体の単精度3つ組宣言を検査する(Path::new("crates/blitz_sim/src/剛体の状態と作用/body.rs"), 原文).is_empty());
    }
}
