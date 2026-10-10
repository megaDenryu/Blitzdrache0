//! 着手順5の第4段階の検収入口。夜の多光源の世界と屋内の多光源の世界を本番の描画経路で走らせ、
//! 読み戻しの決定性・検証層の指摘が0件であること・光の件数を振ったときのGPU時間と割り当ての統計を採る。
//!
//! 判定は4つである。同一の起動の中で撮った2枚がバイト単位で一致することと、そのとき出た割り当ての2行も一致すること、
//! どの実行も検証層の指摘が0件であること、屋内の灯を消したときより灯を点けたときのほうが屋内が明るいことである。
//! **GPU時間には判定を置かない。**
//! 枠の制定は実測を読んでから人が行う(参照: `_doc/設計/クラスタ多光源と点光源の影.md`「判断h」)。
//!
//! 絵の合否も判定に含まれない。書き出したPNGを見て決めるのは親エージェントである。
//! 参照: `_doc/設計/クラスタ多光源と点光源の影.md`「検収戦略(判断i)」

#[path = "多光源クラスタ/assignment.rs"]
mod assignment;
#[path = "多光源クラスタ/determinism.rs"]
mod determinism;
#[path = "多光源クラスタ/error.rs"]
mod error;
#[path = "多光源クラスタ/gpu時間.rs"]
mod gpu時間;
#[cfg(test)]
#[path = "多光源クラスタ/gpu時間tests.rs"]
mod gpu時間tests;
#[path = "多光源クラスタ/interior.rs"]
mod interior;
#[path = "多光源クラスタ/scale.rs"]
mod scale;
#[path = "多光源クラスタ/summary.rs"]
mod summary;
#[path = "多光源クラスタ/屋内の判定.rs"]
mod 屋内の判定;

use std::process::ExitCode;

use error::クラスタ多光源の検収Error;

use crate::verify::検証の出力ルート;
use crate::多光源の世界::world;

pub fn 多光源クラスタを確認する() -> ExitCode {
    match try_検収する(&検証の出力ルート::fromリポジトリのルート()) {
        Ok(要約) => {
            println!("[xtask] cluster-lights成功: {要約}");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] cluster-lights失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

fn try_検収する(出力ルート: &検証の出力ルート) -> Result<String, クラスタ多光源の検収Error> {
    world::try_夜の世界を用意する(出力ルート).map_err(クラスタ多光源の検収Error::検収世界を用意できなかった)?;
    world::try_屋内の世界を用意する(出力ルート).map_err(クラスタ多光源の検収Error::検収世界を用意できなかった)?;
    crate::リリースビルド::try_計測用に構築する("cluster-lights").map_err(クラスタ多光源の検収Error::計測用の構築が失敗した)?;
    let 夜の実行環境 = world::try_夜の世界の実行環境を作る(出力ルート, 出力ルート.置き場().クラスタ多光源の検収().このディレクトリ().clone())?;
    let 屋内の実行環境 = world::try_屋内の世界の実行環境を作る(出力ルート, 出力ルート.置き場().クラスタ多光源の検収().このディレクトリ().clone())?;

    let 夜の絵 = determinism::check同一起動の2枚の一致(&夜の実行環境)?;
    let 結果一覧 = scale::try_光の件数を振って測る(&夜の実行環境)?;
    let 屋内 = interior::try_屋内の明るさを測る(&屋内の実行環境)?;
    屋内の判定::try_明るさの比を判定する(屋内.灯ありの平均輝度, 屋内.灯なしの平均輝度)?;
    summary::表を表示する(&結果一覧);
    Ok(summary::要約を組む(&結果一覧, &屋内, &夜の絵))
}
