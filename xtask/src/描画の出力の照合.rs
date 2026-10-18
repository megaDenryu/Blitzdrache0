//! 描画の出力の照合: `cargo xtask render-digest record <ラベル>` と `cargo xtask render-digest compare <基準のラベル>` の入口。
//! 描画の結果を確かめる検収の入口11本を走らせ、入口が書いたファイルの内容ハッシュと報告の項目を、変更の前に書き出した基準と照合する。
//!
//! 使い方は、変更の前のコミットで基準の表を書き出し、変更の後のコミットで照合する。基準の表の書き出しは入口ごとに2回走らせ、2回で一致したものだけを基準にする。
//! 画像のPNGのように同じコードでも回ごとに変わる出力を基準へ入れると、照合が描画の変化と無関係に落ちるためである。
//! 照合は入口ごとに1回走らせ、基準の全件と突き合わせる。基準に無い入口・失敗した入口・欠けた出力・中身の違う出力を違反にし、
//! 照合した件数と一致した件数を報告する。焼き上げのパスの本数は、sky-lutの報告の項目として照合する。
//! この照合が見ないもの: PNG、生成台帳、対象の拡張子でないファイル、2回の実行で食い違った出力、基準の表の書き出しの後に入口が新しく書いた出力、
//! GPUの時間、画面の目視。基準の表の書き出しと照合は同じ作業ツリーで走らせる(報告の項目は出力の絶対パスを含みうるため)。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断13」の検証の(2)

#[path = "描画の出力の照合/入口の出力def.rs"]
pub(crate) mod 入口の出力def;
#[path = "描画の出力の照合/入口の実行係def.rs"]
mod 入口の実行係def;
#[path = "描画の出力の照合/入口の照合の結果def.rs"]
mod 入口の照合の結果def;
#[path = "描画の出力の照合/出力の相対パスdef.rs"]
pub(crate) mod 出力の相対パスdef;
#[path = "描画の出力の照合/出力の食い違い.rs"]
pub(crate) mod 出力の食い違い;
#[path = "描画の出力の照合/基準のラベルdef.rs"]
pub(crate) mod 基準のラベルdef;
#[path = "描画の出力の照合/基準の表def.rs"]
pub(crate) mod 基準の表def;
#[path = "描画の出力の照合/基準の表のファイルdef.rs"]
pub(crate) mod 基準の表のファイルdef;
#[path = "描画の出力の照合/報告の項目def.rs"]
pub(crate) mod 報告の項目def;
#[path = "描画の出力の照合/更新されたファイルの走査.rs"]
pub(crate) mod 更新されたファイルの走査;
#[path = "描画の出力の照合/検収の入口def.rs"]
pub(crate) mod 検収の入口def;
#[path = "描画の出力の照合/照合errordef.rs"]
pub(crate) mod 照合errordef;
#[path = "描画の出力の照合/照合の集計def.rs"]
pub(crate) mod 照合の集計def;
#[path = "描画の出力の照合/照合係def.rs"]
mod 照合係def;
#[path = "描画の出力の照合/照合置き場def.rs"]
pub(crate) mod 照合置き場def;
#[path = "描画の出力の照合/走査の範囲def.rs"]
pub(crate) mod 走査の範囲def;

use std::process::ExitCode;

pub(crate) use 基準のラベルdef::基準のラベル;
use 照合errordef::描画の出力の照合Error;
use 照合係def::描画の出力の照合係;

/// コマンド行の動作の文字列。コマンドの一覧の引数定義が同じ文字列を選択肢として持つ。
pub(crate) const 基準の表を書き出す動作: &str = "record";
pub(crate) const 照合の動作: &str = "compare";

// コマンド行で選ばれた動作。基準の表の書き出しはそのラベルで基準の表を書き、照合はそのラベルの基準の表と突き合わせる。
enum 照合の動作の選択 {
    基準の表を書き出す(基準のラベル),
    照合する(基準のラベル),
}

pub(crate) fn 描画の出力の基準の表を書き出すか照合する(引数一覧: &[String]) -> ExitCode {
    match try_動作を読む(引数一覧).and_then(try_選択された動作を行う) {
        Ok(要約) => {
            println!("[xtask] render-digest成功: {要約}");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] render-digest失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

fn try_動作を読む(引数一覧: &[String]) -> Result<照合の動作の選択, 描画の出力の照合Error> {
    let [動作, ラベル] = 引数一覧 else {
        return Err(描画の出力の照合Error::引数の形が違う { 渡された数: 引数一覧.len() });
    };
    let ラベル = 基準のラベル::try_new(ラベル)?;
    match 動作.as_str() {
        基準の表を書き出す動作 => Ok(照合の動作の選択::基準の表を書き出す(ラベル)),
        照合の動作 => Ok(照合の動作の選択::照合する(ラベル)),
        _ => Err(描画の出力の照合Error::動作が分からない { 動作: 動作.clone() }),
    }
}

fn try_選択された動作を行う(選択: 照合の動作の選択) -> Result<String, 描画の出力の照合Error> {
    let 照合係 = 描画の出力の照合係::try_new(&crate::verify::検証の出力ルート::fromリポジトリのルート())?;
    match 選択 {
        照合の動作の選択::基準の表を書き出す(ラベル) => 照合係.try_基準の表を書き出す(&ラベル),
        照合の動作の選択::照合する(ラベル) => 照合係.try_照合する(&ラベル),
    }
}
