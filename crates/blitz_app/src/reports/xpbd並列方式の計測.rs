//! @purpose @explain @proof XPBDの並列方式の計測の報告(Issue #35)。ウインドウもスワップチェーンも作らず、ウインドウなし実行のGPUで1つの並列方式を
//! 1つの拘束グラフで刻み数ぶん反復し、位置と乗数の読み戻しをCPUの参照計算(正典式)と突き合わせて機械可読な行として標準出力へ出す。
//! 判定は`cargo xtask xpbd-solver-bench`がこの出力を読んで行い、ここは事実の行だけを出す。
//!
//! 同じ入力で2回走らせて突き合わせるのは、3方式の数値決定性(グラフ彩色と二段階は書く先が自分の拘束と自分の点だけであり、固定小数の
//! 整数の原子加算は結合的でスレッドの順に依らない。数値決定性を持たないのは浮動小数の原子加算だけである)を事実として残すためである。CPUの参照計算との突き合わせは短い実行(比較の刻み数)で別に走らせる。長い実行では単精度の演算順の
//! 差が吊るした布の揺れで増幅され、同じ式であっても軌道が離れるためであり、長い実行は拘束違反の二乗平均平方根で突き合わせる。
//! 題材の組み立ては`計測の題材def`、加速度の予定は`加速度の予定`、参照計算は`cpuの参照計算`、
//! 突き合わせは`comparison`、指紋は`sha256`、行の文言は`lines`が持つ。

#[path = "xpbd並列方式の計測/comparison.rs"]
mod comparison;
#[path = "xpbd並列方式の計測/cpuの参照計算.rs"]
mod cpuの参照計算;
#[path = "xpbd並列方式の計測/lines.rs"]
mod lines;
#[path = "xpbd並列方式の計測/sha256.rs"]
pub(crate) mod sha256;
#[path = "xpbd並列方式の計測/加速度の予定.rs"]
mod 加速度の予定;
#[path = "xpbd並列方式の計測/計測の題材def.rs"]
mod 計測の題材def;

use std::process::ExitCode;

use blitz_render::xpbdソルバーの計測::{XPBD計測の条件, try_xpbdの並列方式をgpuで走らせて読み戻す};

use crate::cli::XPBD並列方式計測の指定;
use crate::error::起動Error;

pub(crate) fn print_xpbd並列方式の計測表(指定: &XPBD並列方式計測の指定) -> ExitCode {
    match try_報告する(指定) {
        Ok(()) => ExitCode::SUCCESS,
        Err(エラー) => {
            eprintln!("XPBDの並列方式の計測の報告に失敗した: {エラー}");
            ExitCode::FAILURE
        }
    }
}

fn try_報告する(指定: &XPBD並列方式計測の指定) -> Result<(), 起動Error> {
    let シェーダー = crate::埋め込みxpbdシェーダー::try_埋め込みxpbdシェーダーを生成する()?;
    let 題材 = 計測の題材def::計測の題材::try_from計測の指定(指定)?;
    let 刻み幅 = 加速度の予定::try_刻み幅()?;
    let 条件 = XPBD計測の条件 {
        方式: 指定.方式,
        反復回数: 指定.反復回数,
        刻みの定数一覧: 加速度の予定::刻みの定数一覧(指定.刻み数, 刻み幅),
    };
    let 比較の条件 = XPBD計測の条件 {
        方式: 指定.方式,
        反復回数: 指定.反復回数,
        刻みの定数一覧: 加速度の予定::刻みの定数一覧(指定.比較の刻み数, 刻み幅),
    };
    let 素材 = 題材.try_to素材()?;
    lines::print題材の行(指定, &題材);
    let 一回目 = try_xpbdの並列方式をgpuで走らせて読み戻す(&素材, &条件, &シェーダー)?;
    let 二回目 = try_xpbdの並列方式をgpuで走らせて読み戻す(&素材, &条件, &シェーダー)?;
    let 比較用 = try_xpbdの並列方式をgpuで走らせて読み戻す(&素材, &比較の条件, &シェーダー)?;
    let 参照 = cpuの参照計算::try_参照計算を回す(&題材, 指定.方式, 指定.刻み数, 指定.反復回数, 刻み幅)?;
    let 比較用の参照 = cpuの参照計算::try_参照計算を回す(&題材, 指定.方式, 指定.比較の刻み数, 指定.反復回数, 刻み幅)?;
    let 突き合わせ = comparison::突き合わせる(&題材, &一回目, &二回目, &参照);
    let 短い突き合わせ = comparison::突き合わせる(&題材, &比較用, &比較用, &比較用の参照);
    lines::print検証層の行(&[&一回目, &二回目, &比較用]);
    lines::print再現性の行(&突き合わせ);
    lines::print収束の行(&突き合わせ, &参照);
    lines::print参照との差の行(指定.比較の刻み数, &短い突き合わせ);
    lines::print資源の行(指定.方式, &一回目);
    crate::reports::gpu時間の表::printパス別gpu時間の表(&一回目.gpu時間の分布一覧);
    crate::reports::gpuのフレーム別の標本::printパス別gpu時間のフレーム別生値(&一回目.刻み別のgpu時間);
    Ok(())
}
