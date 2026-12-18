//! @proof @purpose @contract @see 形の更新番号: 形1つについて、形の中身を変えた適用のたびに1つ進め、戻さない番号。保存の塊の使い回しと、画面の描き直しは、形の識別子とこの番号の組で、形が変わったかを見分ける。
//! 守ること: 同じ形の識別子と同じ更新番号の組は、違う中身の形を指さない。形を変えた適用は、取り消しの適用も含めて、今の番号の次へ進める。形を形Mapへ入れるとき(作る・複製する・やり直しで作り直す・消した形を取り消しで戻す)は、形Mapがその識別子に使った最大の番号の次を当てる。番号はどの道でも前の値へ戻らない。
//! 参照: `_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md` の契約1・契約7。

use blitz_design::{MValueObject, M不変Data};

/// @proof 形の更新番号とは、形1つの中身を変えた適用と、形を形Mapへ入れた適用のたびに進め、戻さない番号のことである。新しいプレハブの形と、ファイルから読んだ形は0である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct 形の更新番号(u64);

impl M不変Data for 形の更新番号 {}
impl MValueObject for 形の更新番号 {}

impl 形の更新番号 {
    pub const fn 番号(&self) -> u64 {
        self.0
    }

    // @explain @external 次の更新番号。u64 を使い切ることは、1秒に10億回進めても500年以上起きない。
    pub(crate) fn 次(&self) -> Self {
        match self.0.checked_add(1) {
            Some(番号) => Self(番号),
            None => panic!("形の更新番号は u64 を使い切らない(破れたのはバグである)"),
        }
    }
}
