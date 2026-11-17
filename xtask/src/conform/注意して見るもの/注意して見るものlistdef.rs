//! 注意して見るもののlistと、閾値以内に戻った記録の件数を持ち、見出しの行と1件1行の表示を組む。
//! 閾値以内に戻った記録とは、経過観察の記録があるが、今の判定がA判定で注意して見る必要の無くなったものである。記録を消してよい目安として件数だけを見出しに書く。

use super::注意して見るものdef::注意して見るもの;
use crate::conform::記録の状態def::記録の状態Kind;

pub struct 注意して見るものList {
    項目list: Vec<注意して見るもの>,
    閾値以内に戻った記録の件数: usize,
}

struct 状態ごとの件数 {
    記録が切れた: usize,
    記録なし: usize,
    経過観察中: usize,
    記録の指す先が無い: usize,
}

impl 注意して見るものList {
    pub const fn empty() -> Self {
        Self {
            項目list: Vec::new(),
            閾値以内に戻った記録の件数: 0,
        }
    }

    pub fn 追加する(&mut self, 項目: 注意して見るもの) {
        self.項目list.push(項目);
    }

    pub fn 閾値以内に戻った記録を数える(&mut self) {
        self.閾値以内に戻った記録の件数 += 1;
    }

    /// 2つのlistを1つにまとめる。行数のlistと型の分量のlistを、1つの表示にするために使う。
    pub fn 合わせる(mut self, 他: Self) -> Self {
        self.項目list.extend(他.項目list);
        self.閾値以内に戻った記録の件数 += 他.閾値以内に戻った記録の件数;
        self
    }

    /// 見出しの行と、並べた1件1行。並び順は `並び順の鍵` が決める。
    pub fn 表示の行list(&self) -> Vec<String> {
        let mut 並べた: Vec<&注意して見るもの> = self.項目list.iter().collect();
        並べた.sort_by_cached_key(|項目| 項目.並び順の鍵());
        let mut 行list = vec![self.見出しの行()];
        行list.extend(並べた.into_iter().map(ToString::to_string));
        行list
    }

    fn 見出しの行(&self) -> String {
        let 件数 = self.状態ごとに数える();
        let 総数 = 件数.記録が切れた + 件数.記録なし + 件数.経過観察中;
        format!(
            "[xtask] conform 注意して見るもの(行数と型の分量。終了コードを変えない): B判定以上か宣言的データリテラルのもの{総数}件(記録が切れた{}件・記録なし{}件・経過観察中{}件)・A判定に戻った記録{}件・記録の指す先が無いもの{}件",
            件数.記録が切れた, 件数.記録なし, 件数.経過観察中, self.閾値以内に戻った記録の件数, 件数.記録の指す先が無い
        )
    }

    fn 状態ごとに数える(&self) -> 状態ごとの件数 {
        let mut 件数 = 状態ごとの件数 {
            記録が切れた: 0,
            記録なし: 0,
            経過観察中: 0,
            記録の指す先が無い: 0,
        };
        for 項目 in &self.項目list {
            match 項目.状態kind() {
                Some(記録の状態Kind::記録が切れた) => 件数.記録が切れた += 1,
                Some(記録の状態Kind::記録なし) => 件数.記録なし += 1,
                Some(記録の状態Kind::経過観察中) => 件数.経過観察中 += 1,
                None => 件数.記録の指す先が無い += 1,
            }
        }
        件数
    }
}
