//! クソゲー1本目「キツネの場所巡り」を実際に遊ぶ入口。担当するのは、これから遊ぶマップの乱数の種を知らせることと、
//! 遊ぶのに要る起動指定を積んでblitz_appを無期限実行で起動することである。世界を開く指定は`fox_tour_launch`が、
//! 種の読み出しは`fox_tour_map_seed`が持つ。
//!
//! この入口を置くのは、遊ぶのに5つの起動指定が要り、それを手で並べると検収が通った条件と違う条件で遊ぶことに
//! なるためである。マップが未生成の環境では先に`cargo xtask gen-game-map --seed <数>`を実行する。

use std::process::ExitCode;

use crate::acceptance::検収の実行名;
use crate::fox_tour_map_seed::乱数の種の読み取り結果;

/// この起動を指す名前。絵を1枚も書き出さないが、失敗の文面がどの起動かを名指すために要る。
const 遊ぶ起動の実行名: 検収の実行名 = 検収の実行名::from定数("fox_tour_play");

pub fn クソゲー1本目を起動する() -> ExitCode {
    これから遊ぶマップの乱数の種を知らせる();
    println!("[xtask] キツネの場所巡りを起動する(Enterではじめる、矢印キーで歩く、Escで終了確認)");
    let 実行環境 = crate::fox_tour_launch::場所巡りの世界を遊ぶ実行環境を作る();
    let 指定 = crate::fox_tour_launch::人が終えるまで世界を開く().値を持つ選択肢を足す("--game", "fox_tour");
    match 実行環境.try_画面へ流したまま走らせる(遊ぶ起動の実行名, &指定) {
        Ok(()) => ExitCode::SUCCESS,
        Err(誤り) => {
            eprintln!("[xtask] {誤り}");
            ExitCode::FAILURE
        }
    }
}

/// どの種の生成物を遊ぶのかを起動の前に出す。`cargo xtask game-fox-tour`が検収の種でマップを作り直すため、
/// 別の種で生成した後に検収を走らせるとマップが黙って入れ替わる。その入れ替わりに気づく手がかりとして出す。
fn これから遊ぶマップの乱数の種を知らせる() {
    match crate::fox_tour_map_seed::場所巡りの世界の生成に使った乱数の種を読む() {
        乱数の種の読み取り結果::読めた種(種) => {
            println!("[xtask] これから遊ぶマップは乱数の種{種}から生成したものである");
        }
        乱数の種の読み取り結果::読めなかった事情(事情) => {
            println!("[xtask] これから遊ぶマップの乱数の種が分からない({事情})");
            println!("[xtask] 種をはっきりさせるには cargo xtask gen-game-map --seed <32ビットの非負整数> でマップを作り直す");
        }
    }
}
