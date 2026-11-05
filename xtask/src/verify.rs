//! 検証の標準列。参照: `.claude/規約/検査とコード健康診断.md` の「機械的強制（変更禁止の設定）」
//!
//! 各段の標準出力と標準エラーは、端末とログのファイルの両方へ同じ流れが行く。ログを書くのは道具自身であり、
//! 呼び出し側のシェルの転送ではない。読む側(実装員と親)がエージェントの要約でなくログの実物を読むためである。
//! 参照: issue #82

mod output;
mod sequence;
mod tee;
#[path = "verify/ビルドのキャッシュの整理.rs"]
mod ビルドのキャッシュの整理;
#[path = "verify/検証のログのファイル名def.rs"]
mod 検証のログのファイル名def;
#[path = "verify/検証のログ置き場def.rs"]
mod 検証のログ置き場def;
#[path = "verify/検証の指定def.rs"]
mod 検証の指定def;
#[path = "verify/検証の段def.rs"]
mod 検証の段def;
#[path = "verify/検証列errordef.rs"]
mod 検証列errordef;
#[path = "verify/検証列の経過def.rs"]
mod 検証列の経過def;

use std::process::ExitCode;

pub(crate) use output::*;
pub(crate) use ビルドのキャッシュの整理::{ビルドの中間データを掃除する, 消さずに一覧だけ出す旗};

use sequence::検証列の実行係;
use 検証のログのファイル名def::検証のログのファイル名;
use 検証のログ置き場def::検証のログ置き場;
use 検証の指定def::検証の指定;
pub(crate) use 検証の指定def::{マージの前を指定する引数, 最初の失敗で止める指定の引数};
use 検証列errordef::検証列Error;

pub fn 検証列を実行する(引数一覧: &[String]) -> ExitCode {
    match try_ログを開いて検証列を走らせる(引数一覧) {
        Ok(終了コード) => 終了コード,
        Err(破れ) => {
            eprintln!("[xtask] 検証列を走らせられなかった: {破れ}");
            ExitCode::FAILURE
        }
    }
}

/// ここが返す破れは、ログをまだ開けていない段階のものだけである。開いた後の破れは実行係が自分のログへ入れて
/// 終了コードへ畳むため、この関数の外の`eprintln!`はログの外を通る唯一の経路であり続ける。
fn try_ログを開いて検証列を走らせる(引数一覧: &[String]) -> Result<ExitCode, 検証列Error> {
    let 指定 = 検証の指定::try_from引数(引数一覧)?;
    let 置き場 = 検証のログ置き場::try_fromいま使っている木(&検証の出力ルート::fromリポジトリのルート())?;
    let ファイル名 = 検証のログのファイル名::try_fromブランチと先端と時刻()?;
    let ログのパス = 置き場.try_ログのファイルを用意する(&ファイル名)?;
    Ok(検証列の実行係::try_ログを開いて作る(ログのパス)?.with検証の指定(指定).ログの場所を告げて全段を走らせる())
}
