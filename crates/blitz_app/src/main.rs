//! 起動バイナリ 兼 コンポジションルート。
//!
//! 責務: ウインドウ生成(winit)と各層の依存の配線だけを行う。
//! ゲームロジック・エンジン処理をここに書いてはならない。

#![forbid(unsafe_code)]

mod app;
mod cli;
mod error;
mod input;
mod reports;
mod smoke;
#[path = "ゲームの既定置き場def.rs"]
mod ゲームの既定置き場def;
#[path = "チェックアウトのパスの宣言.rs"]
mod チェックアウトのパスの宣言;
#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;
#[path = "ホットリロード.rs"]
mod ホットリロード;
#[path = "埋め込みのxpbdシェーダー.rs"]
mod 埋め込みのxpbdシェーダー;
#[path = "実行時アセット置き場def.rs"]
mod 実行時アセット置き場def;
#[path = "画面へ重ねるui.rs"]
mod 画面へ重ねるui;

use std::process::ExitCode;

use blitz_render::クリアカラー;
use winit::event_loop::{ControlFlow, EventLoop};

use app::アプリ;
use error::起動Error;

fn main() -> ExitCode {
    match try_引数を解析して起動要求を実行する() {
        Ok(終了コード) => 終了コード,
        Err(エラー) => {
            eprintln!("起動に失敗した: {エラー}");
            ExitCode::FAILURE
        }
    }
}

fn try_引数を解析して起動要求を実行する() -> Result<ExitCode, 起動Error> {
    let 引数一覧: Vec<String> = std::env::args().skip(1).collect();
    match cli::try_引数を解析する(&引数一覧)? {
        cli::起動要求::大気のベイク済み画像報告 => Ok(reports::大気のベイク済み画像::print大気のベイク済み画像の表()),
        cli::起動要求::遠方環境報告 => Ok(reports::遠方環境::print遠方環境の表()),
        cli::起動要求::派生表現報告 => Ok(reports::遠方環境の派生表現::print遠方環境の派生表現の表()),
        cli::起動要求::太陽天頂区間の境目通過の報告 => Ok(reports::太陽天頂区間の境目通過::print太陽天頂区間の境目通過の表()),
        cli::起動要求::XPBD並列方式計測(指定) => Ok(reports::xpbd並列方式の計測::print_xpbd並列方式の計測表(&指定)),
        cli::起動要求::描画実行(起動設定) => try_ゲームを実行する(*起動設定),
    }
}

fn try_ゲームを実行する(起動設定: cli::起動設定) -> Result<ExitCode, 起動Error> {
    // 既定のクリアカラーは落ち着いた濃紺である。検収の探り色が指定された実行だけ、背景をその線形RGBの色で塗りつぶす。
    let クリアカラー = match 起動設定.読み戻し検収.自動露出の探り色 {
        Some([赤, 緑, 青]) => クリアカラー::try_new(赤, 緑, 青, 1.0)?,
        None => クリアカラー::try_new(0.05, 0.07, 0.12, 1.0)?,
    };

    let イベントループ = EventLoop::new()?;
    イベントループ.set_control_flow(ControlFlow::Poll);

    let mut アプリ = アプリ::try_new(起動設定, クリアカラー)?;
    let 実行の結果 = イベントループ.run_app(&mut アプリ);
    let 起動時エラー = アプリ.take起動時エラー();
    // エラーで返るときも、動作中の組を破棄して描画束の出どころを閉じる。閉じずに捨てると、出どころの閉じ忘れの1行が本当のエラーより先に出る。
    if 実行の結果.is_err() || 起動時エラー.is_some() {
        アプリ.動作中の組を破棄する();
    }
    実行の結果?;
    if let Some(エラー) = 起動時エラー {
        return Err(エラー);
    }

    try_後片付けをして終了コードを決める(アプリ)
}

// 検収で検証層の指摘件数を確かめるための見出し。文字列は`xtask/src/検証層の件数.rs`のコピーと一致していなければならず、
// 食い違いがあると`cargo xtask conform`の文言の検査で弾かれる。
const 検証層の指摘件数の見出し: &str = "検証層のエラー・警告合計件数:";

fn try_後片付けをして終了コードを決める(mut アプリ: アプリ) -> Result<ExitCode, 起動Error> {
    let 検証カウンタ = アプリ.検証カウンタ();
    // レンダラー内部(クエリプール・移動平均・作業領域)の値を出す報告は、破棄より前に行う。
    // 検証カウンタと異なり、破棄後には読めないためである。
    アプリ.print終了時の報告();
    // 参照: `_doc/開発スレッド/開発スレッド_2026-07-20_M0実装.md`「判断3」。
    // 検証カウンタの読み取りは、必ず動作中の組(ゲームのウインドウと動いている世界)の破棄後に行う。
    アプリ.動作中の組を破棄する();

    let Some(検証カウンタ) = 検証カウンタ else {
        return Ok(ExitCode::SUCCESS);
    };
    let 検証層の指摘件数 = 検証カウンタ.指摘件数();
    println!("{検証層の指摘件数の見出し} {検証層の指摘件数}");
    if 検証層の指摘件数 > 0 { Ok(ExitCode::FAILURE) } else { Ok(ExitCode::SUCCESS) }
}
