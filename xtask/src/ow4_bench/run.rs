//! 1つの物量点を1回だけ走らせる工程。受け取るのは物量点とアセットルートと通し番号と計測条件、返すのはその実行で採れた計器一式である。リリース版の実行ファイルを直接起動し、その生存中にプロセスのRAM・VRAMを周期採取しながら、終了時報告をファイルへ受けて読む。
//! 標準出力をファイルへ落とすのは、採取のあいだ誰も読まないパイプが埋まると子プロセスが書き込みで止まるためである。
//! 時間再構成は`--no-taa`で外す。段3b以前に採った値と並べて読むため、パスを1本足した条件へ計測窓を変えない。

use std::time::Duration;

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

use crate::acceptance::{判定の名前, 検収の実行名, 終了時報告};
use crate::memory_sampling::{メモリ最大, 実行しながら採取する, 採取条件};
use crate::release_build::計測の出力のパス;
use crate::report_parse::計数報告;
use crate::streaming_report::ストリーミング要約報告;

use super::condition::計測条件;
use super::error::物量計測Error;
use super::gpu_table::GPU時間;
use super::measure::{CPUの各区間の分布, Vulkan確保};
use launch_arguments::{上限の文字列, 引数を作る};

mod launch_arguments;

/// 計測の本体はリリースビルドで走るが、報告の件数が零でない実行は表へ載せない。
const 検証層のエラーと警告: 判定の名前 = 判定の名前::from定数("検証層のエラーと警告");

const 採取間隔: Duration = Duration::from_secs(1);
/// 打ち切りは異常の検出であって計測の期限ではないため、100倍の物量でも余る長さを取る。
const 制限時間: Duration = Duration::from_secs(300);

pub(super) struct 一回の実行 {
    pub(super) 区間: CPUの各区間の分布,
    pub(super) gpu: GPU時間,
    pub(super) 確保: Vulkan確保,
    pub(super) 計数: 計数報告,
    pub(super) 世界メートル毎テクセル: Vec<f64>, // 距離区分ごとの、シャドウマップの1テクセルが世界で覆う長さ。添字が距離区分番号
    pub(super) 要約: ストリーミング要約報告,
    pub(super) プロセス: メモリ最大, // GPUカウンターを1標本も引けなかった実行では専用VRAMが不在になる
}

pub(super) fn try_走らせる(
    出力先: &計測の出力のパス, 名前: &str, アセットルート: &絶対ディレクトリパス, シェーダー入口: &絶対ファイルパス, 条件: &計測条件
) -> Result<一回の実行, 物量計測Error> {
    let 上限 = 上限の文字列();
    let 引数一覧 = 引数を作る(アセットルート, シェーダー入口, &上限, 条件);
    try_起動引数で走らせる(出力先, 名前, &引数一覧)
}

pub(super) fn try_起動引数で走らせる(出力先: &計測の出力のパス, 名前: &str, 引数一覧: &[String]) -> Result<一回の実行, 物量計測Error> {
    let 標準出力先 = 出力先.実行のログのファイル(名前.to_string());
    let 引数参照: Vec<&str> = 引数一覧.iter().map(String::as_str).collect();
    println!("[xtask] 計測実行{名前}: {}", 引数参照.join(" "));
    let 条件 = 採取条件 {
        起こし方: crate::acceptance::アプリの起こし方::構築済みのリリース版を直に起動する,
        引数一覧: &引数参照,
        採取間隔,
        制限時間,
        標準出力先: Some(&標準出力先),
    };
    let プロセス = 実行しながら採取する(&条件).ok_or_else(|| 物量計測Error::実行が標本を1つも採れなかった { 名前: 名前.to_string() })?;
    let 標準出力 = 標準出力先.try_文字列として読む().map_err(|誤り| 物量計測Error::実行の標準出力を読めなかった { パス: 標準出力先.clone(), 誤り })?;
    let 報告 = 終了時報告::取り込む(&検収の実行名::try_new(名前)?, 標準出力, String::new());
    try_読み取る(&報告, プロセス)
}

/// 注意: ファイルへ落とした標準出力を終了時報告として包み直す。この実行は採取のあいだ標準出力をファイルへ流すため、
/// 起動のセッションからは報告が返らない。
fn try_読み取る(報告: &終了時報告, プロセス: メモリ最大) -> Result<一回の実行, 物量計測Error> {
    let 計数 = crate::report_parse::try_終了時報告から計数報告を取り出す(報告)?;
    検証層のエラーと警告.try_零件であることを課す(計数.検証層の指摘件数)?;
    Ok(一回の実行 {
        区間: super::measure::try_cpu区間を取り出す(報告)?,
        gpu: super::gpu_table::try_取り出す(報告)?,
        確保: super::measure::try_vulkan確保を取り出す(報告)?,
        計数,
        世界メートル毎テクセル: super::measure::try_世界メートル毎テクセルを取り出す(報告)?,
        要約: crate::streaming_report::try_取り出す(報告)?,
        プロセス,
    })
}
