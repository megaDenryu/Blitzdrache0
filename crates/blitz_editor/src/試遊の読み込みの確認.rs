//! ウインドウを作らずに DLL の照合、入口、世界実行の生成と破棄、取り外しを通す起動。

use blitz_engine_shared::blitz_running_world::起動時シーンのプレイヤーの描画先;
use blitz_engine_shared::blitz_world_execution::ホストが使う名前::ゲーム操作の適用の方式;
use blitz_game_dll_loader::{ゲームのDLLの操作Error, 読み込んだゲームのDLL};
use std::process::ExitCode;

const 報告の行の前置き: &str = "[試遊の読み込みの確認]";
const 成功の終了コード: u8 = 0;
const 照合で断った終了コード: u8 = 2;
const そのほかの失敗の終了コード: u8 = 1;

/// 確認の語を読み終えた後の残りの引数を受け取る。確認は引数を取らないため、残りがあれば確認せずに断る。
pub(crate) fn print確認の結果(mut 残りの引数: impl Iterator<Item = String>) -> ExitCode {
    if let Some(余り) = 残りの引数.next() {
        println!("{報告の行の前置き} 確認の起動は引数を取らない。余分な引数「{余り}」を受け取った");
        return ExitCode::from(そのほかの失敗の終了コード);
    }
    match try_置き場のゲームを確認する() {
        Ok(()) => ExitCode::from(成功の終了コード),
        Err(エラー) => {
            println!("{報告の行の前置き} {エラー}");
            match エラー {
                ゲームのDLLの操作Error::照合(_) => ExitCode::from(照合で断った終了コード),
                ゲームのDLLの操作Error::ライブラリ { .. } | ゲームのDLLの操作Error::呼び出しのpanic { .. } | ゲームのDLLの操作Error::後始末のpanic { .. } | ゲームのDLLの操作Error::外せないDLLがある { .. } | ゲームのDLLの操作Error::選択肢 { .. } => {
                    ExitCode::from(そのほかの失敗の終了コード)
                }
            }
        }
    }
}

fn try_置き場のゲームを確認する() -> Result<(), ゲームのDLLの操作Error> {
    let ゲーム = 読み込んだゲームのDLL::try_from置き場()?;
    for 項目 in ゲーム.再生の選択肢list().項目list() {
        println!("{報告の行の前置き} {}: {}", 項目.名前().名前(), 項目.説明());
        drop(ゲーム.try_世界実行を作る(項目.名前(), ゲーム操作の適用の方式::ゲーム操作を通さない, 起動時シーンのプレイヤーの描画先)?);
    }
    ゲーム.try_外す()?;
    println!("{報告の行の前置き} 成功");
    Ok(())
}
