//! @explain @purpose @contract @external @see 部品のプレハブの識別子: 部品ID から決まった手順で作る、部品のプレハブのアセットの識別子。
//! 部品のプレハブの識別子は、建物の見た目のプレハブの中からだけ指されるため、層3の表には載せない。同じ部品ID は、どのプロジェクトでも、道具を何回走らせても同じ識別子になる。
//! 前提: 手順は、128ビットの値に対する FNV-1a のハッシュ(起点の値と素数は公開された定数)である。部品ID の文字列の UTF-8 のバイトを順に混ぜ、32桁の小文字の16進の表記にして `アセットの識別子` へ渡す。
//! 参照: `_doc/設計/置いた建物と動物を部品のモデルで描く実装の設計.md` の判断2。

use blitz_assembly::部品ID;
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::アセットの識別子;

const 起点の値: u128 = 0x6c62272e07bb014262b821756295c58d;
const 素数: u128 = 0x0000000001000000000000000000013b;

/// @explain 部品のプレハブの識別子とは、部品ID 1つにつき1つ決まる、部品のプレハブのアセットの識別子のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 部品のプレハブの識別子(アセットの識別子);

impl M不変Data for 部品のプレハブの識別子 {}
impl MValueObject for 部品のプレハブの識別子 {}

impl 部品のプレハブの識別子 {
    /// @explain 部品ID から、決まった手順で作る。
    pub(crate) fn from部品(部品: &部品ID) -> Self {
        let 値 = 部品.文字列().bytes().fold(起点の値, |途中の値, バイト| (途中の値 ^ u128::from(バイト)).wrapping_mul(素数));
        let 表記 = format!("{値:032x}");
        match アセットの識別子::try_from表記(&表記) {
            Ok(識別子) => Self(識別子),
            Err(エラー) => panic!("32桁の小文字の16進の表記がアセットの識別子として読めるという不変条件が破られた: {エラー}"),
        }
    }

    pub(crate) fn アセットの識別子(&self) -> アセットの識別子 {
        self.0
    }
}
