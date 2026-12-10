//! エディターの台本で開く平らな世界を書き出す足場。台本の検収後に消す。

use std::path::Path;

use blitz_chunk_editing_core::{世界のファイル, 世界の区画割り};
use blitz_editor_core::{ファイル名, 保存できるファイル, 保存先, 絶対ファイルパス};

fn main() -> Result<(), String> {
    let mut 引数 = std::env::args().skip(1);
    let (Some(フォルダー), Some(名前), None) = (引数.next(), 引数.next(), 引数.next()) else {
        return Err("使い方: 平らな世界の足場 <フォルダーの絶対パス> <ファイルの名前.blitzchunk>".to_string());
    };
    平らな世界を書き出す(Path::new(&フォルダー), 名前)
}

fn 平らな世界を書き出す(フォルダー: &Path, 名前: String) -> Result<(), String> {
    if !フォルダー.is_absolute() {
        return Err("フォルダーは絶対パスで指定する".to_string());
    }
    let 名前 = ファイル名::try_new(名前).map_err(|理由| format!("ファイル名を解釈できない: {理由:?}"))?;
    let 名前の表記 = 名前.to_string();
    if Path::new(&名前の表記).extension().is_none_or(|拡張子| 拡張子 != "blitzchunk") {
        return Err("ファイル名の拡張子は .blitzchunk にする".to_string());
    }
    let ファイル = 絶対ファイルパス::try_from起動引数(フォルダー.join(&名前の表記)).map_err(|理由| format!("保存先を決められない: {理由:?}"))?;
    let 世界 = 世界のファイル::平らな世界のファイルを作る(世界の区画割り::新しい世界の区画割り());
    保存先::new(ファイル).try_write保存の内容(&世界.to保存の内容()).map_err(|理由| format!("平らな世界を保存できない: {理由:?}"))?;
    println!("平らな世界のファイルを書き出した: {名前}");
    Ok(())
}
