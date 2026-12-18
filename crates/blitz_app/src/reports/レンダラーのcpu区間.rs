//! @explain レンダラーがフレームごとに測ったCPU区間(フェンス待機・フレームデータ準備・画像取得・記録と送信と提示など)の分布を、区間ごとに1行で表示する。

pub(crate) fn printレンダラーcpu区間(時間一覧: &[blitz_render::CPU区間時間]) {
    if 時間一覧.is_empty() {
        println!("レンダラーCPU区間: 計測できなかった");
        return;
    }
    println!("レンダラーCPU区間(先頭120フレーム除外):");
    print区間の統計の行("フェンス待機", 時間一覧.iter().map(|値| 値.フェンス待機ms).collect());
    print区間の統計の行("フレームデータ準備", 時間一覧.iter().map(|値| 値.フレームデータ準備ms).collect());
    print区間の統計の行("画像取得", 時間一覧.iter().map(|値| 値.画像取得ms).collect());
    print区間の統計の行("記録・送信・提示", 時間一覧.iter().map(|値| 値.記録送信提示ms).collect());
    print区間の統計の行("作業領域更新", 時間一覧.iter().map(|値| 値.作業領域更新ms).collect());
    print区間の統計の行("描画記録・送信・提示", 時間一覧.iter().map(|値| 値.描画記録送信提示ms).collect());
}

fn print区間の統計の行(名前: &str, 時間一覧: Vec<f64>) {
    let Some(統計) = blitz_running_world::フレーム間隔から統計を集計する(&時間一覧) else {
        return;
    };
    println!(
        "  {名前}: 平均 {:.4} / p50 {:.4} / p95 {:.4} / p99 {:.4} / 最大 {:.4} ms",
        統計.平均ミリ秒, 統計.五十パーセンタイル値ミリ秒, 統計.九十五パーセンタイル値ミリ秒, 統計.九十九パーセンタイル値ミリ秒, 統計.最大ミリ秒
    );
}
