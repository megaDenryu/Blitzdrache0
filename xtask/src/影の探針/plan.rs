//! 周回数や物量といった実行の指定の引数解釈。担当するのは引数の語から実行の指定を作ることだけであり、
//! 軸そのものと文字列は`axis`が、軸ごとにどの条件を並べるかは`axis_cases`が、条件1つが何を既定から変えるかは`case`が、
//! 条件が使うアセットの世界は`measurement_world`が持つ。

#[path = "plan/axis.rs"]
mod axis;
#[path = "plan/軸ごとの条件.rs"]
mod 軸ごとの条件;
#[path = "plan/case.rs"]
mod case;
#[path = "plan/計測世界def.rs"]
mod 計測世界def;
#[path = "plan/周回数.rs"]
mod 周回数;

use super::error::律速切り分けの計測Error;

pub(in crate::影の探針) use axis::振る軸;
pub(in crate::影の探針) use 軸ごとの条件::軸の条件一覧;
pub(in crate::影の探針) use case::{条件の時刻, 計測条件};
pub(in crate::影の探針) use 計測世界def::計測世界;
pub(in crate::影の探針) use 周回数::決める as 周回数を決める;

pub(super) struct 実行の指定 {
    pub(super) 軸: 振る軸,
    pub(super) 指定された周回数: Option<usize>, // `--rounds`で与えられた周回数。実際に回す数は条件数が決まってから`周回数を決める`が求める
    pub(super) チャンクあたり個体数: usize,
    pub(super) 一日内時刻の秒: u32,
}

/// 代表物量。25チャンクで常駐100,026個体になる密度であり、第8段が代表物量として選んだ点と同じである。
const 既定のチャンクあたり個体数: usize = 4_000;
/// 低い太陽(17時)。`csm-seam`が継ぎ目の検収に使う時刻と同じである。
const 既定の一日内時刻の秒: u32 = 61_200;

pub(super) fn try_引数を読む(引数一覧: &[String]) -> Result<実行の指定, 律速切り分けの計測Error> {
    let mut 軸 = None;
    let mut 指定された周回数 = None;
    let mut チャンクあたり個体数 = 既定のチャンクあたり個体数;
    let mut 一日内時刻の秒 = 既定の一日内時刻の秒;
    let mut 残り = 引数一覧.iter();
    while let Some(語) = 残り.next() {
        match 語.as_str() {
            "--rounds" => 指定された周回数 = Some(try_数を読む(語, 残り.next())?),
            "--chunk-instances" => チャンクあたり個体数 = try_数を読む(語, 残り.next())?,
            "--time-of-day" => {
                let 秒 = try_数を読む(語, 残り.next())?;
                一日内時刻の秒 = u32::try_from(秒).map_err(|_| 律速切り分けの計測Error::一日内時刻の秒が32ビットに収まらない { 秒 })?;
            }
            _ => 軸 = Some(axis::try_文字列から読む(語)?),
        }
    }
    let 軸 = 軸.ok_or_else(|| 律速切り分けの計測Error::振る軸を渡されなかった { 選べる軸: axis::文字列を並べる() })?;
    if 指定された周回数 == Some(0) {
        return Err(律速切り分けの計測Error::周回数が零である);
    }
    Ok(実行の指定 {
        軸,
        指定された周回数,
        チャンクあたり個体数,
        一日内時刻の秒,
    })
}

fn try_数を読む(引数名: &str, 語: Option<&String>) -> Result<usize, 律速切り分けの計測Error> {
    let 語 = 語.ok_or_else(|| 律速切り分けの計測Error::引数の次に値が無い { 引数名: 引数名.to_string() })?;
    語.parse().map_err(|_| 律速切り分けの計測Error::引数の値を数として読めない {
        引数名: 引数名.to_string(), 語: 語.clone()
    })
}
