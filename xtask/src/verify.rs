//! @see @explain @contract @purpose コード健康診断の標準列。参照: `.claude/規約/検査とコード健康診断.md` の「機械的強制（変更禁止の設定）」
//!
//! 各段の標準出力と標準エラーは、端末とログのファイルの両方へ同じ内容が流れる。ログを書くのはこのコマンド自身であり、
//! 呼び出し側のシェルが転送して書くのではない。読む側(実装員と親)がエージェントの要約でなくログの実物を読むためである。
//! 参照: issue #82

mod output;
mod sequence;
mod tee;
#[path = "verify/コード健康診断のログのファイル名def.rs"]
mod コード健康診断のログのファイル名def;
#[path = "verify/コード健康診断のログ保存先def.rs"]
mod コード健康診断のログ保存先def;
#[path = "verify/コード健康診断の実行error.rs"]
mod コード健康診断の実行error;
#[path = "verify/コード健康診断の指定def.rs"]
mod コード健康診断の指定def;
#[path = "verify/コード健康診断の時間の履歴def.rs"]
mod コード健康診断の時間の履歴def;
#[path = "verify/コード健康診断の時間の行def.rs"]
mod コード健康診断の時間の行def;
#[path = "verify/コード健康診断の段def.rs"]
mod コード健康診断の段def;
#[path = "verify/コード健康診断の範囲def.rs"]
mod コード健康診断の範囲def;
#[path = "verify/コード健康診断の経過def.rs"]
mod コード健康診断の経過def;
#[path = "verify/ビルドのキャッシュの整理.rs"]
mod ビルドのキャッシュの整理;
#[path = "verify/ビルドの出力の全消去def.rs"]
mod ビルドの出力の全消去def;
#[path = "verify/ログ付きの出力係def.rs"]
mod ログ付きの出力係def;
#[path = "verify/工程の時間def.rs"]
mod 工程の時間def;
#[path = "verify/裏の子プロセスdef.rs"]
mod 裏の子プロセスdef;
#[path = "verify/裏の段の管理def.rs"]
mod 裏の段の管理def;

use std::process::ExitCode;

pub(crate) use output::*;
pub(crate) use ビルドのキャッシュの整理::{ビルドの中間データを掃除する, 消さずに一覧だけ出す旗};

use sequence::コード健康診断の実行係;
use コード健康診断のログのファイル名def::コード健康診断のログのファイル名;
use コード健康診断のログ保存先def::コード健康診断のログ保存先;
use コード健康診断の実行error::コード健康診断の実行Error;
use コード健康診断の指定def::コード健康診断の指定;
pub(crate) use コード健康診断の指定def::最初の失敗で止める指定の引数;
use コード健康診断の時間の履歴def::コード健康診断の時間の履歴;
pub(crate) use コード健康診断の範囲def::{マージの前を指定する引数, 定期のクリーンビルドを指定する引数};
use ビルドの出力の全消去def::ビルドの出力の全消去;

pub fn コード健康診断を実行する(引数list: &[String]) -> ExitCode {
    match try_ログを開いてコード健康診断を走らせる(引数list) {
        Ok(終了コード) => 終了コード,
        Err(エラー) => {
            eprintln!("[xtask] コード健康診断を走らせられなかった: {エラー}");
            ExitCode::FAILURE
        }
    }
}

/// @contract この関数が返すエラーは、ログをまだ開けていない段階のものだけである。ログを開いた後のエラーは実行係がログへ出力して
/// 終了コードにするため、呼び出し側の`eprintln!`はログに書かれず直接標準エラーへ出る唯一の箇所である。
fn try_ログを開いてコード健康診断を走らせる(引数list: &[String]) -> Result<ExitCode, コード健康診断の実行Error> {
    let 指定 = コード健康診断の指定::try_from引数(引数list)?;
    let 出力ルート = コード健康診断の出力ルート::fromリポジトリのルート();
    let ログ保存先 = コード健康診断のログ保存先::try_fromいま使っている出力の木(&出力ルート)?;
    let 時間の履歴 = コード健康診断の時間の履歴::try_fromいま使っている出力の木(&出力ルート)?;
    let ファイル名 = コード健康診断のログのファイル名::try_fromブランチと先端と時刻()?;
    let ログのパス = ログ保存先.try_ログのファイルを用意する(&ファイル名)?;
    let 全消去 = 指定
        .ビルドの出力を全消去してから実行するか()
        .then(|| ビルドの出力の全消去::try_fromいま使っている出力の木(&出力ルート))
        .transpose()
        .map_err(コード健康診断の実行Error::ビルドの出力を全消去できなかった)?;
    let 実行係 = コード健康診断の実行係::try_ログを開いて作る(ログのパス)?.withコード健康診断の指定(指定).with時間の履歴(時間の履歴);
    let 実行係 = match 全消去 {
        Some(全消去) => 実行係.withビルドの出力の全消去(全消去),
        None => 実行係,
    };
    Ok(実行係.ログの場所を告げて全段を走らせる())
}
