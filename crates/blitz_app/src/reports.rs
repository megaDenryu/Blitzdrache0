//! 終了時に要求された計測値をコンソールへ表示する。どの報告をどの順で出すかの取りまとめは`app::exit_report`、
//! 起動直後に出す構成の要約は`composition`にある。

pub(crate) mod composition;
pub(crate) mod game;
#[path = "reports/gpuのフレーム別の標本.rs"]
pub(crate) mod gpuのフレーム別の標本;
#[path = "reports/gpu時間の表.rs"]
pub(crate) mod gpu時間の表;
pub(crate) mod streaming;
#[path = "reports/xpbd並列方式の計測.rs"]
pub(crate) mod xpbd並列方式の計測;
#[path = "reports/クラスタの割り当て.rs"]
pub(crate) mod クラスタの割り当て;
#[path = "reports/ストリーミングの要約.rs"]
pub(crate) mod ストリーミングの要約;
#[path = "reports/動きベクトル.rs"]
pub(crate) mod 動きベクトル;
#[path = "reports/大気のパス.rs"]
pub(crate) mod 大気のパス;
#[path = "reports/大気のベイク済み画像.rs"]
pub(crate) mod 大気のベイク済み画像;
#[path = "reports/天空状態.rs"]
pub(crate) mod 天空状態;
#[path = "reports/太陽の角度.rs"]
pub(crate) mod 太陽の角度;
#[path = "reports/太陽天頂区間の跨ぎ.rs"]
pub(crate) mod 太陽天頂区間の跨ぎ;
#[path = "reports/実表示間隔.rs"]
pub(crate) mod 実表示間隔;
#[path = "reports/局所可視性.rs"]
pub(crate) mod 局所可視性;
#[path = "reports/布のxpbd参照比較.rs"]
pub(crate) mod 布のxpbd参照比較;
#[path = "reports/影のgpu時間.rs"]
pub(crate) mod 影のgpu時間;
#[path = "reports/影の距離区分の割り当て.rs"]
pub(crate) mod 影の距離区分の割り当て;
#[path = "reports/描画の発行.rs"]
pub(crate) mod 描画の発行;
#[path = "reports/時間再構成.rs"]
pub(crate) mod 時間再構成;
#[path = "reports/点光源の影.rs"]
pub(crate) mod 点光源の影;
#[path = "reports/空の代表画素.rs"]
pub(crate) mod 空の代表画素;
#[path = "reports/空中遠近の最遠距離.rs"]
pub(crate) mod 空中遠近の最遠距離;
#[path = "reports/立方体画像の面境界.rs"]
pub(crate) mod 立方体画像の面境界;
#[path = "reports/終了時の報告.rs"]
pub(crate) mod 終了時の報告;
#[path = "reports/自動露出.rs"]
pub(crate) mod 自動露出;
#[path = "reports/遠方環境.rs"]
pub(crate) mod 遠方環境;
#[path = "reports/遠方環境のキー.rs"]
pub(crate) mod 遠方環境のキー;
#[path = "reports/遠方環境の派生表現.rs"]
pub(crate) mod 遠方環境の派生表現;
#[path = "reports/遠方環境の消費の照合.rs"]
pub(crate) mod 遠方環境の消費の照合;

use crate::app::フレーム時間統計;

pub(crate) fn gpuメモリ統計を表示する(統計: &blitz_render::GPUメモリ統計) {
    println!("Vulkanメモリ確保:");
    println!("  現在確保数: {}", 統計.現在確保数());
    println!("  最大同時確保数: {}", 統計.最大同時確保数());
    println!("  デバイス上限: {}", 統計.デバイス上限());
    println!("  用途別現在量:");
    for 確保量 in 統計.用途別確保量() {
        println!("    {}: {} bytes", 確保量.用途().名称(), 確保量.バイト数());
    }
}

pub(crate) fn レンダラーcpu区間を表示する(時間一覧: &[blitz_render::CPU区間時間]) {
    if 時間一覧.is_empty() {
        println!("レンダラーCPU区間: 計測できなかった");
        return;
    }
    println!("レンダラーCPU区間(先頭120フレーム除外):");
    区間を表示する("フェンス待機", 時間一覧.iter().map(|値| 値.フェンス待機ms).collect());
    区間を表示する("フレームデータ準備", 時間一覧.iter().map(|値| 値.フレームデータ準備ms).collect());
    区間を表示する("画像取得", 時間一覧.iter().map(|値| 値.画像取得ms).collect());
    区間を表示する("記録・送信・提示", 時間一覧.iter().map(|値| 値.記録送信提示ms).collect());
    区間を表示する("作業領域更新", 時間一覧.iter().map(|値| 値.作業領域更新ms).collect());
    区間を表示する("描画記録・送信・提示", 時間一覧.iter().map(|値| 値.描画記録送信提示ms).collect());
}

/// 可視判定と個体別LODが1フレーム分の走査で占めたメインスレッド時間。粗判定・個体判定・段分類・可視ID列の並べ替えは
/// 1回の走査に融合しているため、実装に忠実な最小の区間はこの1つである(参照: `_doc/設計/植生インスタンスと物量計測.md`「物量計測と折れ点の規則」)。
pub(crate) fn 可視個体の選別の区間を表示する(統計: Option<&フレーム時間統計>) {
    let Some(統計) = 統計 else {
        println!("インスタンスCPU区間: 計測できなかった(ウォームアップ後のフレームがない)");
        return;
    };
    println!("インスタンスCPU区間(先頭120フレーム除外):");
    println!(
        "  可視個体の選別(粗判定・個体判定・段分類・可視ID並べ替え): 標本{} / 平均 {:.4} / p50 {:.4} / p95 {:.4} / p99 {:.4} / 最大 {:.4} ms",
        統計.標本数, 統計.平均ミリ秒, 統計.五十パーセンタイル値ミリ秒, 統計.九十五パーセンタイル値ミリ秒, 統計.九十九パーセンタイル値ミリ秒, 統計.最大ミリ秒
    );
}

fn 区間を表示する(名前: &str, 時間一覧: Vec<f64>) {
    let Some(統計) = crate::app::フレーム間隔から統計を集計する(&時間一覧) else {
        return;
    };
    println!(
        "  {名前}: 平均 {:.4} / p50 {:.4} / p95 {:.4} / p99 {:.4} / 最大 {:.4} ms",
        統計.平均ミリ秒, 統計.五十パーセンタイル値ミリ秒, 統計.九十五パーセンタイル値ミリ秒, 統計.九十九パーセンタイル値ミリ秒, 統計.最大ミリ秒
    );
}

pub(crate) fn フレーム時間統計を表示する(統計: &フレーム時間統計) {
    println!("CPU側フレーム間隔(FIFO提示待ち込み、先頭120フレーム除外):");
    println!("  標本数: {}", 統計.標本数);
    println!("  平均: {:.4} ms", 統計.平均ミリ秒);
    println!("  p50: {:.4} ms", 統計.五十パーセンタイル値ミリ秒);
    println!("  p95: {:.4} ms", 統計.九十五パーセンタイル値ミリ秒);
    println!("  p99: {:.4} ms", 統計.九十九パーセンタイル値ミリ秒);
    println!("  最大: {:.4} ms", 統計.最大ミリ秒);
    println!("  25ms超過: {}回", 統計.二十五ミリ秒超過数);
}
