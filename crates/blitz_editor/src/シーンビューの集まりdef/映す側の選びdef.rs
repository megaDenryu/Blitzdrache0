//! @rejected この値はどこにも持たない。ファイルを映すパネルの持ち主の集まりのメソッド(`ファイルを映すパネルの持ち主の集まり::calc映す側の選び`)が、読むたびに求める。クリック・コマンドの適用・取り消しで選びが替わった同じフレームの中で、古い選びを読まないためである。
//! @contract 世界の側の選びは、層5の `選択対象パネル` の選んでいる物をそのまま包む。ゲームオブジェクトの選びは世界の選びとは別に持たれるため、映す側を替えても、替える前の側の選びは残る。
//! @see `_doc/設計/シーン構造の実装の設計.md` の判断7と判断13。

use blitz_chunk_editing_view::選んでいるシーンの物;
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::開いている編集ファイルの識別子;
use blitz_prefab_editing_core::ゲームオブジェクトの識別子;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum 映す側の選び {
    シーン(Option<選んでいるシーンの物>),
    映しているプレハブ {
        ファイル: 開いている編集ファイルの識別子,
        選んでいるゲームオブジェクト: Option<ゲームオブジェクトの識別子>,
    }, // @purpose 選んでいないとき、映す側が無しのときと区別して表示するため、ファイルを持つ
    無し,
}

impl M不変Data for 映す側の選び {}
impl MValueObject for 映す側の選び {}
