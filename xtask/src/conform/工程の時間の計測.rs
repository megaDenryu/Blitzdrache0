//! 工程の時間の計測: `cargo xtask conform` の工程ごとの所要時間を標準エラー(stderr。ターミナルで直接打てば画面に出るだけで残らず、コード健康診断員が回すときはログのファイルに残る)へ1行ずつ出す。受け取るのは工程の名前と工程の本体、返すのは工程の本体の戻り値である。
//! 出す行は `[xtask] conform の時間: <工程の名前> <ミリ秒>ms` の形で、検査の判定にも終了コードにも関わらない。

use std::time::{Duration, Instant};

pub(super) fn 工程の時間を測る<T>(工程の名前: &str, 工程: impl FnOnce() -> T) -> T {
    let 始まり = Instant::now();
    let 結果 = 工程();
    eprintln!("[xtask] conform の時間: {工程の名前} {}ms", 始まり.elapsed().as_millis());
    結果
}

/// 工程を測り、かかった時間を累計へ足す。ファイルごとに繰り返す工程の合計を、最後に1行で出すために使う。
pub(super) fn 時間を測って足す<T>(累計: &mut Duration, 工程: impl FnOnce() -> T) -> T {
    let 始まり = Instant::now();
    let 結果 = 工程();
    *累計 += 始まり.elapsed();
    結果
}

/// 累計した時間を、`工程の時間を測る` と同じ形で1行出す。
pub(super) fn 累計の時間を出す(工程の名前: &str, 累計: Duration) {
    eprintln!("[xtask] conform の時間: {工程の名前} {}ms", 累計.as_millis());
}
