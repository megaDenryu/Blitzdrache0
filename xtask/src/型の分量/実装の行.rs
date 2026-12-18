//! @purpose @explain implブロックの開始行から、実装対象として書かれた経路の文字列を読み取る。トレイト実装は `for` の後ろが対象。
//!
//! `crate::far::設定`のように段が書かれていれば段ごと返す。段を落として型名だけにすると、同じ名前の定義が
//! 複数あるときにどの定義のimplかを言えなくなる。段の意味を解くのは`型の経路`が行う。

#[path = "実装の行/実装kind.rs"]
mod 実装kind;

pub use 実装kind::実装Kind;

const 経路の終端文字: [char; 4] = ['<', '{', ' ', '('];

pub fn 実装対象の経路の文字列(行: &str) -> Option<String> {
    let 整形 = 行.trim();
    if 整形.starts_with("//") {
        return None;
    }
    let 残り = 整形.strip_prefix("impl")?;
    if !残り.starts_with(char::is_whitespace) && !残り.starts_with('<') {
        return None;
    }
    let 型部 = ジェネリクス引数を飛ばす(残り.trim_start());
    let 対象 = 型部.rsplit_once(" for ").map_or(型部, |(_, 後ろ)| 後ろ);
    let 文字列 = 経路を切り出す(対象);
    if 文字列.is_empty() { None } else { Some(文字列) }
}

/// @explain implブロックの開始行がトレイトの実装か固有の実装か。実装対象の前に`for`を挟むならトレイトの実装である。
pub fn 実装kindを読み取る(行: &str) -> 実装Kind {
    let 型部 = ジェネリクス引数を飛ばす(行.trim().strip_prefix("impl").unwrap_or_default().trim_start());
    if 型部.contains(" for ") { 実装Kind::トレイト } else { 実装Kind::固有 }
}

/// @explain `impl<'a, T: Into<U>>` の山括弧を釣り合いで数えて読み飛ばす。
/// `Fn() -> u32` のような境界内の矢印は閉じ括弧と区別できないため、飽和減算で破綻を避ける。
fn ジェネリクス引数を飛ばす(文字列: &str) -> &str {
    if !文字列.starts_with('<') {
        return 文字列;
    }
    let mut 深さ: usize = 0;
    for (位置, 文字) in 文字列.char_indices() {
        match 文字 {
            '<' => 深さ += 1,
            '>' => {
                深さ = 深さ.saturating_sub(1);
                if 深さ == 0 {
                    return 文字列.get(位置 + 1..).unwrap_or_default().trim_start();
                }
            }
            _ => {}
        }
    }
    文字列
}

fn 経路を切り出す(文字列: &str) -> String {
    文字列.trim_start().chars().take_while(|文字| !経路の終端文字.contains(文字)).collect()
}
