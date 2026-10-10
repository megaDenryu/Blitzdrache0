//! 照合の集計: 検収の入口11本の照合の結果を足し合わせた件数。入口ごとの結果と違反を受け取り、違反を端末へ並べ、
//! 最後に照合全体の合否と要約を返す。
//!
//! 違反を並べる行は`[xtask] render-digestの違反:`で始める。利用者がログをこの行で探すためである。

use super::入口の照合の結果def::入口の照合の結果;
use super::基準のラベルdef::基準のラベル;
use super::検収の入口def::検収の入口;
use super::照合errordef::描画の出力の照合Error;
#[cfg(test)]
#[path = "照合の集計def/合否tests.rs"]
mod 合否tests;

#[derive(Debug, Default)]
pub(super) struct 照合の集計 {
    違反の件数: usize,
    照合した件数: usize,
    一致した件数: usize,
    基準に無い件数: usize,
}

impl 照合の集計 {
    // 入口1本を照合できなかった違反を足す。理由は呼び出し側が文にして渡す。
    pub(super) fn 入口の違反を足す(&mut self, 理由: &str) {
        eprintln!("[xtask] render-digestの違反: {理由}");
        self.違反の件数 += 1;
    }

    // 入口1本の照合の結果を足し、食い違いを1件ずつ違反として並べる。
    pub(super) fn 入口の結果を足す(&mut self, 入口: 検収の入口, 結果: &入口の照合の結果) {
        for 食い違い in 結果.食い違い() {
            eprintln!("[xtask] render-digestの違反: {入口}の{食い違い}");
        }
        println!(
            "[xtask] render-digest: {入口}は基準の{}件のうち{}件が一致し、基準に無い{}件は照合しなかった",
            結果.照合した件数(),
            結果.一致した件数(),
            結果.基準に無い件数()
        );
        self.違反の件数 += 結果.食い違い().len();
        self.照合した件数 += 結果.照合した件数();
        self.一致した件数 += 結果.一致した件数();
        self.基準に無い件数 += 結果.基準に無い件数();
    }

    // 違反が1件でもあれば照合の失敗を、無ければ件数の要約を返す。
    pub(super) fn try_to結末(&self, 基準のラベル: &基準のラベル) -> Result<String, 描画の出力の照合Error> {
        if self.違反の件数 > 0 {
            return Err(描画の出力の照合Error::照合の違反があった { 件数: self.違反の件数 });
        }
        Ok(format!(
            "{}本の入口で、基準{基準のラベル}の{}件のうち{}件が一致した。基準に無い{}件は照合しなかった",
            検収の入口::全部.len(),
            self.照合した件数,
            self.一致した件数,
            self.基準に無い件数
        ))
    }
}
