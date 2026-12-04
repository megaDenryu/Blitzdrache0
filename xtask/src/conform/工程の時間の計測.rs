//! 工程の時間の計測: `cargo xtask conform` の工程ごとの所要時間を標準エラーへ1行ずつ出す。受け取るのは工程の名前と工程の本体、返すのは工程の本体の戻り値である。
//! 出す行は `[xtask] conform の時間: <工程の名前> <ミリ秒>ms` の形で、検査の判定にも終了コードにも関わらない。

use std::time::Instant;

pub(super) fn 工程の時間を測る<T>(工程の名前: &str, 工程: impl FnOnce() -> T) -> T {
    let 始まり = Instant::now();
    let 結果 = 工程();
    eprintln!("[xtask] conform の時間: {工程の名前} {}ms", 始まり.elapsed().as_millis());
    結果
}
