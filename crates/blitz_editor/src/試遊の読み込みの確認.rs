//! ウインドウを作らずに DLL の照合、入口、世界実行の生成と破棄、取り外しを通す起動。

use std::process::ExitCode;
use blitz_engine_shared::blitz_running_world::起動時シーンのプレイヤーの描画先;
use blitz_engine_shared::blitz_world_execution::ホストが使う名前::ゲーム操作の適用の方式;
use blitz_game_dll_loader::{ゲームのDLLの操作Error, 読み込んだゲームのDLL};
use crate::起動の指定def::起動の指定の読み込みError;

const 試遊の読み込みの確認の語: &str = "--playtest-load-check";
const 報告の行の前置き: &str = "[試遊の読み込みの確認]";

pub(crate) fn 起動の引数から確認する() -> Option<ExitCode> {
    let mut 引数 = std::env::args().skip(1);
    if 引数.next().as_deref() != Some(試遊の読み込みの確認の語) {
        return None;
    }
    if let Some(余り) = 引数.next() {
        eprintln!("{報告の行の前置き} {}", 起動の指定の読み込みError::知らない引数(余り));
        return Some(ExitCode::FAILURE);
    }
    Some(match try_置き場のゲームを確認する() {
        Ok(()) => ExitCode::SUCCESS,
        Err(理由) => {
            eprintln!("{報告の行の前置き} {理由}");
            match 理由 {
                ゲームのDLLの操作Error::照合(_) => ExitCode::from(2),
                ゲームのDLLの操作Error::ライブラリ { .. }
                | ゲームのDLLの操作Error::呼び出しのpanic { .. }
                | ゲームのDLLの操作Error::後始末のpanic { .. }
                | ゲームのDLLの操作Error::外せないDLLがある { .. }
                | ゲームのDLLの操作Error::選択肢 { .. } => ExitCode::FAILURE,
            }
        }
    })
}

fn try_置き場のゲームを確認する() -> Result<(), ゲームのDLLの操作Error> {
    let ゲーム = 読み込んだゲームのDLL::try_置き場から読み込む()?;
    for (選択肢, 説明) in ゲーム.再生の選択肢の一覧().選択肢list() {
        println!("{報告の行の前置き} {}: {説明}", 選択肢.名前());
        drop(ゲーム.try_世界実行を作る(選択肢, ゲーム操作の適用の方式::ゲーム操作を通さない, 起動時シーンのプレイヤーの描画先)?);
    }
    ゲーム.try_外す()?;
    println!("{報告の行の前置き} 成功");
    Ok(())
}
