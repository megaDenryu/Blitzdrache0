//! ビルドの中間データの掃除の入口。差分ビルドの中間データ・codexレビュー用のビルドの出力先・
//! 作業ツリーごとのビルドの出力先を、実在するものだけ消し、消した対象と解放した容量を1行ずつ表示する。
//!
//! Cargoは条件が変わって別の単位になった中間データを消さないため、掃除の仕組みがCargo自体に無い。
//! 開発者が消さない限り増え続け、3日の作業で500件を超えた実測がある。
//! 参照: [Issue #61](https://github.com/megaDenryu/Blitzdrache0/issues/61)。

#[path = "ビルドのキャッシュの整理/candidate.rs"]
mod candidate;
#[path = "ビルドのキャッシュの整理/collect.rs"]
mod collect;
#[path = "ビルドのキャッシュの整理/error.rs"]
mod error;
#[path = "ビルドのキャッシュの整理/mode.rs"]
mod mode;
#[path = "ビルドのキャッシュの整理/role.rs"]
mod role;
#[path = "ビルドのキャッシュの整理/subject.rs"]
mod subject;
#[path = "ビルドのキャッシュの整理/占める容量def.rs"]
mod 占める容量def;

use std::process::ExitCode;

use crate::verify::コード健康診断の出力ルート;
use error::掃除Error;
use mode::掃除の指定;
use 占める容量def::占める容量;

pub(crate) use mode::{上限を超えたときだけ消す旗, 消さずに一覧だけ出す旗};

pub(crate) fn ビルドの中間データを掃除する(引数一覧: &[String]) -> ExitCode {
    let 指定 = match 掃除の指定::try_from引数一覧(引数一覧) {
        Ok(指定) => 指定,
        Err(知らない語) => {
            eprintln!("[xtask] clean-build-cacheが知らない引数を受け取った: {知らない語}(受け取るのは{消さずに一覧だけ出す旗}と{上限を超えたときだけ消す旗}だけである)");
            return ExitCode::FAILURE;
        }
    };
    match try_掃除する(指定) {
        Ok(解放した容量) => {
            println!("[xtask] clean-build-cache成功: {}{解放した容量}", 指定.合計の見出し());
            ExitCode::SUCCESS
        }
        Err(破れ) => {
            eprintln!("[xtask] clean-build-cache失敗: {破れ}");
            ExitCode::FAILURE
        }
    }
}

fn try_掃除する(指定: 掃除の指定) -> Result<占める容量, 掃除Error> {
    let 出力ルート = コード健康診断の出力ルート::fromリポジトリのルート();
    let いま使っている木 = 出力ルート.try_いま使っている木().map_err(掃除Error::出力の木を決められなかった)?;
    let mut 合計 = 占める容量::無し();
    for 候補 in collect::try_掃除の候補を集める(&出力ルート, いま使っている木.外部の道具へ渡すパス())? {
        合計 = 合計.足す(候補.try_報告して処理する(指定)?);
    }
    Ok(合計)
}
