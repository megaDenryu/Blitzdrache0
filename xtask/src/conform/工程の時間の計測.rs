//! 工程の時間の計測: `cargo xtask conform` の工程ごとの所要時間を測り、標準エラー(stderr。ターミナルで直接打てば画面に出るだけで残らず、コード健康診断員が回すときはログのファイルに残る)へ1行ずつ出し、同じ値を集計へ溜める。
//! 受け取るのは工程の名前と工程の本体、返すのは工程の本体の戻り値である。集計は実行の終わりに `工程の時間の履歴` が1行のファイルへ書き足す。
//! 出す行は `[xtask] conform の時間: <工程の名前> <ミリ秒>ms` の形で、検査の判定にも終了コードにも関わらない。

use std::cell::RefCell;
use std::time::{Duration, Instant};

/// 1回の実行で溜めた工程ごとの所要時間。同じ名前の工程は足し合わせ、初めて現れた順に持つ。工程は入れ子になるため、書き換えの借用は足す瞬間だけに限り、工程の本体を走らせている間は持たない。
pub(crate) struct 工程の所要時間の集計 {
    工程一覧: RefCell<Vec<(String, Duration)>>,
}

impl 工程の所要時間の集計 {
    pub(crate) fn new() -> Self {
        Self { 工程一覧: RefCell::new(Vec::new()) }
    }

    pub(crate) fn 測る<T>(&self, 工程の名前: &str, 工程: impl FnOnce() -> T) -> T {
        let 始まり = Instant::now();
        let 結果 = 工程();
        self.累計を出す(工程の名前, 始まり.elapsed());
        結果
    }

    /// 累計した時間を、`測る` と同じ形で1行出し、集計へ足す。ファイルごとに繰り返す工程の合計を、最後に1行で出すために使う。
    pub(crate) fn 累計を出す(&self, 工程の名前: &str, 累計: Duration) {
        eprintln!("[xtask] conform の時間: {工程の名前} {}ms", 累計.as_millis());
        let mut 工程一覧 = self.工程一覧.borrow_mut();
        match 工程一覧.iter_mut().find(|(名前, _)| 名前 == 工程の名前) {
            Some((_, 溜めた時間)) => *溜めた時間 += 累計,
            None => 工程一覧.push((工程の名前.to_string(), 累計)),
        }
    }

    /// 工程の名前とミリ秒の組を、初めて現れた順に返す。
    pub(super) fn ミリ秒の一覧(&self) -> Vec<(String, u64)> {
        self.工程一覧.borrow().iter().map(|(名前, 時間)| (名前.clone(), ミリ秒へ写す(*時間))).collect()
    }

    /// 名前の工程のミリ秒。まだ測っていなければ無い。
    pub(super) fn ミリ秒(&self, 工程の名前: &str) -> Option<u64> {
        self.工程一覧.borrow().iter().find(|(名前, _)| 名前 == 工程の名前).map(|(_, 時間)| ミリ秒へ写す(*時間))
    }
}

/// 所要時間をミリ秒へ写す。u64 に収まらない長さ(約5億8千万年)は上限へ丸める。
fn ミリ秒へ写す(時間: Duration) -> u64 {
    u64::try_from(時間.as_millis()).unwrap_or(u64::MAX)
}

/// 工程を測り、かかった時間を累計へ足す。ファイルごとに繰り返す工程の合計を、最後に1行で出すために使う。
pub(super) fn 時間を測って足す<T>(累計: &mut Duration, 工程: impl FnOnce() -> T) -> T {
    let 始まり = Instant::now();
    let 結果 = 工程();
    *累計 += 始まり.elapsed();
    結果
}
