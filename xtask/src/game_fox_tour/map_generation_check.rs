//! 種からのマップ生成が満たすべき2つの性質の検収。受け取るのは種、返すのは要約である。
//! クリーンな2つの生成がバイト一致することは`determinism`が、同じ種での再実行が1本も焼き直さないことは
//! `incremental`が確かめる。ファイルの畳み込みは共有の`ファイルごとの内容ハッシュの表`、焼き直した本数の読み取りは`tally_line`が、
//! コンパイラの標準出力から検収が読む行の取り出しは`compile_report`が、焼く工程が置いた個体とカタログの個体数の
//! 突き合わせは`tally_agreement`が持つ。
//!
//! 増分・決定性・続く撮影はすべて検収専用ルートを使い、遊ぶ世界とリポジトリ内のソースへ書かない。
//! 参照: `_doc/設計/大規模世界の生成と遠景.md`

mod capacity;
mod check_root;
mod compile_report;
mod determinism;
mod incremental;
mod scatter_reference;
mod tally_agreement;
mod tally_line;

use blitz_asset_compiler::{マップ生成の乱数の種, 世界の広がり};

use super::error::場所巡りの通しの検収Error;
use crate::acceptance::判定の名前;

const 散布の個体数: 判定の名前 = 判定の名前::from定数("実行時カタログが持つ個体数の合計");

pub(super) fn check種からの生成(種: マップ生成の乱数の種) -> Result<String, 場所巡りの通しの検収Error> {
    check世界の生成(種, 世界の広がり::場所巡りの既定値(), check_root::生成検収の親ディレクトリ::場所巡り)
}

pub(crate) fn check大規模世界(種: マップ生成の乱数の種, 広がり: 世界の広がり) -> Result<String, 場所巡りの通しの検収Error> {
    let 要約 = check世界の生成(種, 広がり, check_root::生成検収の親ディレクトリ::大規模世界)?;
    check_root::try_大規模世界の計測入力以外を掃除する()?;
    Ok(要約)
}

fn check世界の生成(種: マップ生成の乱数の種, 広がり: 世界の広がり, 親: check_root::生成検収の親ディレクトリ) -> Result<String, 場所巡りの通しの検収Error> {
    let 増分 = incremental::check同じ種での再実行が焼き直さないこと(種, 広がり, 親)?;
    let (決定性, コンパイルの報告) = determinism::check同じ種から同じバイト列が出ること(種, 広がり, 親)?;
    let 散布 = check散布が効いたこと(&コンパイルの報告)?;
    let 個体数の突き合わせ = tally_agreement::check焼く工程とカタログの個体数が一致すること(&コンパイルの報告)?;
    let 遠景報告 = コンパイルの報告.遠景の沈みの行().cloned();
    // 遠景を焼かない世界では容量の検査そのものが対象を持たない。無いことを黙って通さず、要約が名指す。
    let 遠景 = match &遠景報告 {
        Some(報告) => {
            let 容量 = capacity::check遠景容量(報告, 広がり).map_err(場所巡りの通しの検収Error::遠景容量検収が失敗した)?;
            format!("{容量}、{報告}")
        }
        None => "遠景地形を焼かない世界であり、遠景の容量の検査は対象を持たない".to_string(),
    };
    Ok(format!("{決定性}、{増分}、{散布}、{個体数の突き合わせ}、{遠景}"))
}

/// 散布が効いたことは生成物の中身に現れないため、報告が出した個体数の合計が0でないことを唯一の証拠にする。
/// 0件を通すと、宣言を消した実行や密度を0にした実行が、絵を見るまで気づかれずに緑で通る。
fn check散布が効いたこと(報告: &compile_report::コンパイルの報告) -> Result<String, 場所巡りの通しの検収Error> {
    let 合計 = 報告.try_個体数の合計を読む()?;
    散布の個体数.try_下限を課す(合計, 1)?;
    Ok(format!("散布と同居を合わせた個体数の合計は{合計}体だった"))
}

pub(super) fn 撮影用の実行時アセットルート() -> crate::acceptance::実行時アセットルート {
    check_root::検収用のルート::実行時形式の一度目(check_root::生成検収の親ディレクトリ::場所巡り).実行時アセットルートとして読む()
}

pub(crate) use scatter_reference::{try_散布なしの対照を焼く, 散布対照の実行時形式パス};

pub(crate) fn 大規模世界の計測入力パス() -> blitz_file::絶対ディレクトリパス {
    check_root::大規模世界の計測入力パス()
}
