//! @explain @purpose @contract 実行時個体IDの昇順の走査: 個体構成要素格納先が返す、個体と値を実行時個体IDの昇順に返す反復子。
//! 中身の反復子を私有のフィールドに持ち、作る関数を本体の中に閉じる。`blitz_ecs` の外からこの型を作れないため、
//! この型であることが「実行時個体IDの昇順に並んでいる」ことの証拠になり、突き合わせ(`iter両方を持つ個体`)はこの型だけを受ける。
//! 共有の値を返す走査と可変の値を返す走査の両方を、中身の反復子の型引数で表す。

use crate::本体::個体の識別と生存::ゲーム世界の実行時個体ID;

/// @explain 個体構成要素格納先だけが作る、個体と値を実行時個体IDの昇順に返す走査。
pub struct 実行時個体IDの昇順の走査<中身の走査> {
    中身の走査: 中身の走査,
}

impl<中身の走査, 値> 実行時個体IDの昇順の走査<中身の走査>
where
    中身の走査: Iterator<Item = (ゲーム世界の実行時個体ID, 値)>,
{
    // @contract 前提: 呼び出し側は、中身の走査が実行時個体IDの昇順に並んでいることを保証する。
    pub(in crate::本体) fn from昇順に並んだ走査(中身の走査: 中身の走査) -> Self {
        Self { 中身の走査 }
    }
}

impl<中身の走査, 値> Iterator for 実行時個体IDの昇順の走査<中身の走査>
where
    中身の走査: Iterator<Item = (ゲーム世界の実行時個体ID, 値)>,
{
    type Item = (ゲーム世界の実行時個体ID, 値);

    fn next(&mut self) -> Option<Self::Item> {
        self.中身の走査.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.中身の走査.size_hint()
    }
}
