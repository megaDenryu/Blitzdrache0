//! @explain @purpose @contract @coupled 実行時個体IDの昇順の合流走査: IDの昇順に並んだ2つの走査を突き合わせ、両方に現れる個体だけを返す反復子。
//! 2つの格納先の密な列がどちらも実行時個体IDの昇順である(契約25)ことに依り、片方を走査して他方を探す形を採らないのは、
//! 両方を可変に貸す走査を安全なRustの反復子として書けるのがこの形だけだからである。1回の反復でヒープを確保しない。
//!
//! 前提: 2つの走査はどちらも実行時個体IDの昇順に並んでいる。公開の入口 `iter両方を持つ個体` は、格納先だけが作れる
//! `実行時個体IDの昇順の走査` しか受けず、格納先はその走査を作る前に並び順の崩れを panic で止めるため、ここでは確認しない。

use std::cmp::Ordering;
use std::iter::Peekable;

use crate::本体::個体の識別と生存::ゲーム世界の実行時個体ID;

pub(crate) struct 実行時個体IDの昇順の合流走査<ひとつ目の走査, ふたつ目の走査>
where
    ひとつ目の走査: Iterator,
    ふたつ目の走査: Iterator,
{
    ひとつ目の走査: Peekable<ひとつ目の走査>,
    ふたつ目の走査: Peekable<ふたつ目の走査>,
}

impl<ひとつ目の走査, ふたつ目の走査, ひとつ目の値, ふたつ目の値> 実行時個体IDの昇順の合流走査<ひとつ目の走査, ふたつ目の走査>
where
    ひとつ目の走査: Iterator<Item = (ゲーム世界の実行時個体ID, ひとつ目の値)>,
    ふたつ目の走査: Iterator<Item = (ゲーム世界の実行時個体ID, ふたつ目の値)>,
{
    pub(crate) fn new(ひとつ目の走査: ひとつ目の走査, ふたつ目の走査: ふたつ目の走査) -> Self {
        Self {
            ひとつ目の走査: ひとつ目の走査.peekable(),
            ふたつ目の走査: ふたつ目の走査.peekable(),
        }
    }
}

impl<ひとつ目の走査, ふたつ目の走査, ひとつ目の値, ふたつ目の値> Iterator for 実行時個体IDの昇順の合流走査<ひとつ目の走査, ふたつ目の走査>
where
    ひとつ目の走査: Iterator<Item = (ゲーム世界の実行時個体ID, ひとつ目の値)>,
    ふたつ目の走査: Iterator<Item = (ゲーム世界の実行時個体ID, ふたつ目の値)>,
{
    type Item = (ゲーム世界の実行時個体ID, ひとつ目の値, ふたつ目の値);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let ひとつ目の個体 = self.ひとつ目の走査.peek()?.0;
            let ふたつ目の個体 = self.ふたつ目の走査.peek()?.0;
            match ひとつ目の個体.cmp(&ふたつ目の個体) {
                Ordering::Less => {
                    self.ひとつ目の走査.next();
                }
                Ordering::Greater => {
                    self.ふたつ目の走査.next();
                }
                Ordering::Equal => {
                    let (個体, ひとつ目の値) = self.ひとつ目の走査.next()?;
                    let (_, ふたつ目の値) = self.ふたつ目の走査.next()?;
                    return Some((個体, ひとつ目の値, ふたつ目の値));
                }
            }
        }
    }
}
