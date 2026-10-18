//! テストの範囲の追跡: パスの組み立ての検査が、`#[cfg(test)]` を付けた項目の波括弧の中を数えないために、コードの断片を順に読んで波括弧の深さを追う状態。
//! 受け取るのはコードの断片、答えるのは今の位置がテストの範囲の中かである。

/// `#[cfg(test)]` を付けた項目の波括弧の中に居るかを、コードの波括弧の深さで追う状態。`#[cfg(test)] mod 名前;` のように波括弧を開く前に `;` で閉じた項目は、別のファイルを指すだけであるため範囲を作らない。
#[derive(Default)]
pub(super) struct テストの範囲の追跡 {
    深さ: usize,
    属性を見た: bool,
    範囲の外の深さ: Option<usize>,
}

impl テストの範囲の追跡 {
    pub(super) fn コードを読む(&mut self, コード: &str) {
        for (位置, 文字) in コード.char_indices() {
            if コード[位置..].starts_with("#[cfg(test)]") {
                self.属性を見た = true;
            }
            match 文字 {
                '{' => {
                    if self.属性を見た && self.範囲の外の深さ.is_none() {
                        self.範囲の外の深さ = Some(self.深さ);
                    }
                    self.属性を見た = false;
                    self.深さ += 1;
                }
                '}' => {
                    self.深さ = self.深さ.saturating_sub(1);
                    if self.範囲の外の深さ == Some(self.深さ) {
                        self.範囲の外の深さ = None;
                    }
                }
                ';' => self.属性を見た = false,
                _ => {}
            }
        }
    }

    pub(super) fn 中か(&self) -> bool {
        self.範囲の外の深さ.is_some()
    }
}
