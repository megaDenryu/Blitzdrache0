//! 書き捨ての足場: 小さなプレハブと空の世界を持つプロジェクトフォルダーを、エディターの保存の形で書く。
//! 引数は1つ、プロジェクトフォルダーの絶対パス。書いた2つのファイルのパスと、プレハブの表記を標準出力に1行ずつ出す。
//! 失敗は標準エラーに理由を出し、終了コード 1 で終える。
//! 参照: `_doc/設計/実行中のプレハブの出し入れと描画の実装の設計.md` の節「筋書きの足場の命令」。

use std::path::Path;
use std::process::ExitCode;

use blitz_chunk_editing_core::世界のファイル;
use blitz_editor_core::{保存先, 保存できるファイル};
use blitz_file::絶対ファイルパス;
use blitz_prefab_editing_core::{アセットの識別子, プレハブ};

const プレハブの表記: &str = "00000000000000000000000000c0ffee";
const プレハブのファイル名: &str = "筋書きのプレハブ.blitzprefab";
const 世界のファイル名: &str = "筋書きの世界.blitzchunk";

fn main() -> ExitCode {
    let 引数list: Vec<String> = std::env::args().skip(1).collect();
    let [フォルダー] = 引数list.as_slice() else {
        eprintln!("筋書きのプロジェクトを書く足場: 引数は1つ、プロジェクトフォルダーの絶対パス");
        return ExitCode::FAILURE;
    };
    match try_プロジェクトを書く(Path::new(フォルダー)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(理由) => {
            eprintln!("筋書きのプロジェクトを書く足場: 書けなかった: {理由}");
            ExitCode::FAILURE
        }
    }
}

// プレハブと世界のファイルを書き、2つのパスとプレハブの表記を標準出力に出す。
fn try_プロジェクトを書く(フォルダー: &Path) -> Result<(), String> {
    let プレハブのパス = 絶対ファイルパス::try_from起動引数(フォルダー.join(プレハブのファイル名)).map_err(|エラー| format!("プレハブのパスを作れなかった: {エラー}"))?;
    let 世界のパス = 絶対ファイルパス::try_from起動引数(フォルダー.join(世界のファイル名)).map_err(|エラー| format!("世界のファイルのパスを作れなかった: {エラー}"))?;
    try_プレハブを書く(プレハブのパス.clone())?;
    try_世界のファイルを書く(世界のパス.clone())?;
    println!("{}", プレハブのパス.外部の道具へ渡すパス().display());
    println!("{}", 世界のパス.外部の道具へ渡すパス().display());
    println!("{プレハブの表記}");
    Ok(())
}

// 根の下に箱の形を持つゲームオブジェクトが1つのプレハブを、保存の内容にして書く。
fn try_プレハブを書く(パス: 絶対ファイルパス) -> Result<(), String> {
    let 識別子 = アセットの識別子::try_from表記(プレハブの表記).map_err(|エラー| format!("プレハブの表記が正しくない: {エラー}"))?;
    let プレハブの中身 = プレハブ::fromアセットの識別子(識別子);
    let 保存の内容 = プレハブの中身.to保存の内容();
    保存先::new(パス).try_write保存の内容(&保存の内容).map_err(|エラー| format!("プレハブを書けなかった: {エラー}"))
}

// 新しい既定の世界のファイルを、保存の内容にして書く。
fn try_世界のファイルを書く(パス: 絶対ファイルパス) -> Result<(), String> {
    let 世界の中身 = 世界のファイル::default();
    let 保存の内容 = 世界の中身.to保存の内容();
    保存先::new(パス).try_write保存の内容(&保存の内容).map_err(|エラー| format!("世界のファイルを書けなかった: {エラー}"))
}
