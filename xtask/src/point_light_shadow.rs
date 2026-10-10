//! 着手順5の第5段階(点光源の影)の検収入口。屋内の多光源の世界と夜の多光源の世界を本番の描画経路で走らせ、
//! 影が壁を遮ることと、影付きの灯2件が別々の立方体を読んでいることを画素の領域で判定し、計器を表にする。
//!
//! 判定は4つである。屋内の6領域が影の有無と灯の有無で宣言どおりに動くこと、夜の4領域が灯ごとの影の形どおりに動くこと、
//! どの実行も検証層の指摘が0件であること、点光源の影の計器が件数から導いた値と一致することである。
//! **GPU時間には判定を置かない。** 枠の制定は実測を読んでから人が行う
//! (参照: `_doc/設計/クラスタ多光源と点光源の影.md`「判断h」)。
//!
//! 絵の合否も判定に含まれない。書き出したPNGを見て決めるのは親エージェントである。
//! 参照: `_doc/設計/クラスタ多光源と点光源の影.md`「第5段階の検収の入口」

mod error;
mod instrument;
mod instrument_judgment;
mod interior_judgment;
mod interior_measure;
mod interior_region;
mod night_judgment;
mod night_measure;
mod night_region;
mod region;
mod shadow_count_scale;
mod summary;

use std::process::ExitCode;

use error::点光源の影の検収Error;

use crate::multi_light_world::world;
use crate::verify::検証の出力ルート;

pub fn 点光源の影を確認する() -> ExitCode {
    match try_検収する(&検証の出力ルート::fromリポジトリのルート()) {
        Ok(要約) => {
            println!("[xtask] point-light-shadow成功: {要約}");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] point-light-shadow失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

fn try_検収する(出力ルート: &検証の出力ルート) -> Result<String, 点光源の影の検収Error> {
    world::try_屋内の世界を用意する(出力ルート).map_err(点光源の影の検収Error::検収世界を用意できなかった)?;
    world::try_夜の世界を用意する(出力ルート).map_err(点光源の影の検収Error::検収世界を用意できなかった)?;
    crate::release_build::try_計測用に構築する("point-light-shadow").map_err(点光源の影の検収Error::計測用の構築が失敗した)?;
    let 屋内の実行環境 = world::try_屋内の世界の実行環境を作る(出力ルート, 出力ルート.置き場().点光源の影の検収().このディレクトリ().clone())?;
    let 夜の実行環境 = world::try_夜の世界の実行環境を作る(出力ルート, 出力ルート.置き場().点光源の影の検収().このディレクトリ().clone())?;

    let 屋内 = interior_measure::try_屋内を3条件で撮る(&屋内の実行環境)?;
    summary::屋内の領域の表を表示する(&屋内.領域一覧);
    interior_judgment::check屋内の領域(&屋内.領域一覧)?;

    let 夜 = night_measure::try_夜の世界を影付きの件数3つで撮る(&夜の実行環境)?;
    summary::夜の領域の表を表示する(&夜.領域一覧);
    night_judgment::check夜の領域(&夜.領域一覧)?;
    instrument_judgment::check点光源の影の計器(&夜.影付き2件の計器)?;
    instrument_judgment::check夜の世界の絞りが落としたか(&夜.影付き2件の計器)?;

    let 計器一覧 = shadow_count_scale::try_影付きの件数を振って点光源の影の計器を採る(&屋内の実行環境)?;
    summary::点光源の影の計器の表を表示する(&計器一覧);
    for 計器 in &計器一覧 {
        instrument_judgment::check点光源の影の計器(計器)?;
    }
    Ok(summary::検収の要約を組む(&夜.影付き2件の計器, &[&屋内.影付きの絵, &屋内.影なしの絵, &夜.絵]))
}
