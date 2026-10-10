//! 検証の標準列。参照: CLAUDE.md「機械的強制」
//!
//! 各段の標準出力と標準エラーは、端末とログのファイルの両方へ同じ流れが行く。ログを書くのは道具自身であり、
//! 呼び出し側のシェルの転送ではない。読む側(実装員と親)がエージェントの要約でなくログの実物を読むためである。
//! 参照: issue #82

mod clean_build_cache;
mod log_error;
mod log_file_name;
mod log_place;
mod output;
mod sequence;
mod tee;
mod utc_moment;

use std::process::ExitCode;

pub(crate) use clean_build_cache::{ビルドの中間データを掃除する, 消さずに一覧だけ出す旗};
pub(crate) use output::*;

use log_error::検証列Error;
use log_file_name::検証のログのファイル名;
use log_place::検証のログの置き場;
use sequence::検証列の実行係;

pub fn 検証列を実行する() -> ExitCode {
    match try_ログを開いて検証列を走らせる() {
        Ok(終了コード) => 終了コード,
        Err(破れ) => {
            eprintln!("[xtask] 検証列を走らせられなかった: {破れ}");
            ExitCode::FAILURE
        }
    }
}

/// ここが返す破れは、ログをまだ開けていない段階のものだけである。開いた後の破れは実行係が自分のログへ入れて
/// 終了コードへ畳むため、この関数の外の`eprintln!`はログの外を通る唯一の経路であり続ける。
fn try_ログを開いて検証列を走らせる() -> Result<ExitCode, 検証列Error> {
    let 置き場 = 検証のログの置き場::try_fromいま使っている木(&検証の出力ルート::fromリポジトリのルート())?;
    let ファイル名 = 検証のログのファイル名::try_fromブランチと先端と時刻()?;
    let ログのパス = 置き場.try_ログのファイルを用意する(&ファイル名)?;
    Ok(検証列の実行係::try_ログを開いて作る(ログのパス)?.ログの場所を告げて全段を走らせる())
}
