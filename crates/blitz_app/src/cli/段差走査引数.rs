//! @purpose @explain @contract @coupled `--ibl-step-scan <最初の境目通過番号>,<境目通過の件数>`と`--ibl-step-control <境目通過番号>`の解析。
//! 担当する工程は「1つの語を段差走査の指定へ直す」ことである。
//!
//! 境目通過そのものでなく一覧の中の番号で受け取るのは、どの区間識別をどの向きで通過するかを起動側が決めないためである。
//! 番号の一覧は`--report-sun-zenith-crossings`が出す一覧と同じであり、指定が一覧の外へ出たときは
//! 走査の組み立てが名指しして落とす。

use std::slice::Iter;

use super::値の引数::try_次の値を読む;
use super::{実行の指定の解析Error, 起動モード};
use crate::app::時刻と天空::段差走査の指定;

/// @explain 引数名で範囲と対照を分ける。どちらも起動モードを返すため、値の読み方だけが違う。
pub(super) fn try_parse引数(引数: &mut Iter<String>, 引数名: &str) -> Result<起動モード, 実行の指定の解析Error> {
    let 値 = &try_次の値を読む(引数, 引数名, 実行の指定の解析Error::段差走査範囲不正)?;
    if 引数名 == "--ibl-step-control" {
        return Ok(起動モード::段差走査実行 {
            走査指定: 段差走査の指定::対照 {
                境目通過番号: try_parse成分の語(値, 値)?
            },
        });
    }
    let 成分一覧: Vec<&str> = 値.split(',').collect();
    let [最初の境目通過番号, 境目通過の件数] = 成分一覧.as_slice() else {
        return Err(実行の指定の解析Error::段差走査範囲不正(format!("最初の境目通過番号,境目通過の件数の2つでない: {値}")));
    };
    Ok(起動モード::段差走査実行 {
        走査指定: 段差走査の指定::try_new(try_parse成分の語(最初の境目通過番号, 値)?, try_parse成分の語(境目通過の件数, 値)?)?,
    })
}

fn try_parse成分の語(語: &str, 全体: &str) -> Result<u16, 実行の指定の解析Error> {
    語.trim().parse().map_err(|エラー| 実行の指定の解析Error::段差走査範囲不正(format!("{全体}の成分を数として読めない: {エラー}")))
}
