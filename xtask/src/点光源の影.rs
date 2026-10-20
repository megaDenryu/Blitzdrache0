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

#[path = "点光源の影/error.rs"]
mod error;
#[path = "点光源の影/instrument.rs"]
mod instrument;
#[path = "点光源の影/region.rs"]
mod region;
#[path = "点光源の影/shadow_count_scale.rs"]
mod shadow_count_scale;
#[path = "点光源の影/summary.rs"]
mod summary;
#[path = "点光源の影/夜の判定.rs"]
mod 夜の判定;
#[path = "点光源の影/夜の計測.rs"]
mod 夜の計測;
#[path = "点光源の影/夜の領域.rs"]
mod 夜の領域;
#[path = "点光源の影/屋内の判定.rs"]
mod 屋内の判定;
#[path = "点光源の影/屋内の計測.rs"]
mod 屋内の計測;
#[path = "点光源の影/屋内の領域.rs"]
mod 屋内の領域;
#[path = "点光源の影/計器の判定.rs"]
mod 計器の判定;

use std::process::ExitCode;

use error::点光源の影の検収Error;

use crate::verify::検証の出力ルート;
use crate::多光源の世界::world;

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
    crate::リリースビルド::try_計測用に構築する("point-light-shadow").map_err(点光源の影の検収Error::計測用の構築が失敗した)?;
    let 屋内の実行環境 = world::try_屋内の世界の実行環境を作る(出力ルート, 出力ルート.置き場().点光源の影の検収().このディレクトリ().clone())?;
    let 夜の実行環境 = world::try_夜の世界の実行環境を作る(出力ルート, 出力ルート.置き場().点光源の影の検収().このディレクトリ().clone())?;

    let 屋内 = 屋内の計測::try_屋内を3条件で撮る(&屋内の実行環境)?;
    summary::print屋内の領域の表(&屋内.領域一覧);
    屋内の判定::check屋内の領域(&屋内.領域一覧)?;

    let 夜 = 夜の計測::try_夜の世界を影付きの件数3つで撮る(&夜の実行環境)?;
    summary::print夜の領域の表(&夜.領域一覧);
    夜の判定::check夜の領域(&夜.領域一覧)?;
    計器の判定::check点光源の影の計器(&夜.影付き2件の計器)?;
    計器の判定::check夜の世界の絞りが落としたか(&夜.影付き2件の計器)?;

    let 計器一覧 = shadow_count_scale::try_影付きの件数を振って点光源の影の計器を採る(&屋内の実行環境)?;
    summary::print点光源の影の計器の表(&計器一覧);
    for 計器 in &計器一覧 {
        計器の判定::check点光源の影の計器(計器)?;
    }
    Ok(夜.影付き2件の計器.to検収の要約(&[&屋内.影付きの絵, &屋内.影なしの絵, &夜.絵]))
}
