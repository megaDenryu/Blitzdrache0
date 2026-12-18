//! @explain @contract 工程の時間の計測: `cargo xtask conform` の工程ごとの所要時間を測り、標準エラー(stderr。ターミナルで直接打てば画面に出るだけで残らず、健康診断の入口が回すときはログのファイルに残る)へ1行ずつ出し、同じ値を集計へ溜める。
//! 受け取るのは工程の名前と工程の本体、返すのは工程の本体の戻り値である。集計は実行の終わりに `工程の時間の履歴` が1行のファイルへ書き足す。
//! 出す行は `[xtask] conform の時間: <工程の名前> <ミリ秒>ms` の形で、検査の判定にも終了コードにも関わらない。

use std::cell::RefCell;
use std::time::{Duration, Instant};

/// @explain 測った1つの工程。親は、この工程を測り始めたときにすでに測っていた(入れ子の外側の)工程の名前で、入れ子でなければ無い。
pub(super) struct 測った工程 {
    pub(super) 名前: String,
    pub(super) 親: Option<String>,
    pub(super) 所要時間: Duration,
}

/// @explain @purpose 1回の実行で測った工程の一覧を、測り始めた順に持つ。今測っている工程の名前を外側から順に持ち、新しい工程の親をそこから決める。工程は入れ子になるため、書き換えの借用は足す瞬間だけに限り、工程の本体を走らせている間は持たない。
pub(crate) struct 工程の所要時間の集計 {
    工程一覧: RefCell<Vec<測った工程>>,
    測っている最中の名前: RefCell<Vec<String>>,
}

impl 工程の所要時間の集計 {
    pub(crate) fn new() -> Self {
        Self {
            工程一覧: RefCell::new(Vec::new()),
            測っている最中の名前: RefCell::new(Vec::new()),
        }
    }

    pub(crate) fn 測る<T>(&self, 工程の名前: &str, 工程: impl FnOnce() -> T) -> T {
        let 位置 = self.測り始める(工程の名前);
        let 始まり = Instant::now();
        let 結果 = 工程();
        let 所要時間 = 始まり.elapsed();
        self.測り終える(位置, 所要時間);
        eprintln!("[xtask] conform の時間: {工程の名前} {}ms", 所要時間.as_millis());
        結果
    }

    /// @explain @purpose 累計した時間を、`測る` と同じ形で1行出し、今測っている工程の子として足す。ファイルごとに繰り返す工程の合計を、最後に1行で出すために使う。
    pub(crate) fn 累計を出す(&self, 工程の名前: &str, 累計: Duration) {
        eprintln!("[xtask] conform の時間: {工程の名前} {}ms", 累計.as_millis());
        let 親 = self.測っている最中の名前.borrow().last().cloned();
        self.工程一覧.borrow_mut().push(測った工程 {
            名前: 工程の名前.to_string(),
            親,
            所要時間: 累計,
        });
    }

    /// @explain 工程を一覧へ足し、今測っている工程にする。一覧の中の位置を返す。
    fn 測り始める(&self, 工程の名前: &str) -> usize {
        let mut 測っている最中の名前 = self.測っている最中の名前.borrow_mut();
        let mut 工程一覧 = self.工程一覧.borrow_mut();
        工程一覧.push(測った工程 {
            名前: 工程の名前.to_string(),
            親: 測っている最中の名前.last().cloned(),
            所要時間: Duration::ZERO,
        });
        測っている最中の名前.push(工程の名前.to_string());
        工程一覧.len() - 1
    }

    fn 測り終える(&self, 位置: usize, 所要時間: Duration) {
        self.測っている最中の名前.borrow_mut().pop();
        if let Some(工程) = self.工程一覧.borrow_mut().get_mut(位置) {
            工程.所要時間 = 所要時間;
        }
    }

    /// @explain 測り始めた順に、名前・親の名前・ミリ秒を返す。
    pub(super) fn 工程のミリ秒一覧(&self) -> Vec<(String, Option<String>, u64)> {
        self.工程一覧.borrow().iter().map(|工程| (工程.名前.clone(), 工程.親.clone(), ミリ秒へ写す(工程.所要時間))).collect()
    }

    /// @explain 名前の工程のミリ秒。まだ測っていなければ無い。
    pub(super) fn ミリ秒(&self, 工程の名前: &str) -> Option<u64> {
        self.工程一覧.borrow().iter().find(|工程| 工程.名前 == 工程の名前).map(|工程| ミリ秒へ写す(工程.所要時間))
    }
}

/// @explain 所要時間をミリ秒へ写す。u64 に収まらない長さ(約5億8千万年)は上限へ丸める。
fn ミリ秒へ写す(時間: Duration) -> u64 {
    u64::try_from(時間.as_millis()).unwrap_or(u64::MAX)
}

/// @explain @purpose 工程を測り、かかった時間を累計へ足す。ファイルごとに繰り返す工程の合計を、最後に1行で出すために使う。
pub(super) fn 時間を測って足す<T>(累計: &mut Duration, 工程: impl FnOnce() -> T) -> T {
    let 始まり = Instant::now();
    let 結果 = 工程();
    *累計 += 始まり.elapsed();
    結果
}
