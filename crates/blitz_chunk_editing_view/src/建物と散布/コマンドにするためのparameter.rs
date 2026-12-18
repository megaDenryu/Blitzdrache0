//! @purpose @rejected @contract @see コマンドにするためのParameter: パネルが求める操作を世界のファイルのコマンドにするために、層6が揃えて渡す必須の入力の組(`MParameter`)。
//! シーンビューの中心が地面に当たらないことと、建物を選んでいないことは、どちらも操作が正しく扱う状態であり、指定を省いたことではない。そのため `Option` でなく、意味を名指す選択肢の列挙で持つ(設計オントロジー 2.6 の `MParameter` の法則)。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「建物の約束」の規則1・5と`_doc/設計/ネイティブ版エディターの使い方.md`「4.6 建物」。

use blitz_chunk_editing_core::{チャンク中心から測った水平の位置, 建物の識別子, 編集中のチャンク};
use blitz_design::{MParameter, MValueObject, M不変Data};

/// @proof 視野の中心が指す地面とは、シーンビューの中心を通る視線の光線が地面に当たった点か、地面に当たらないことかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 視野の中心が指す地面 {
    指している(チャンク中心から測った水平の位置),
    地面に当たらない,
}

impl M不変Data for 視野の中心が指す地面 {}
impl MValueObject for 視野の中心が指す地面 {}

impl 視野の中心が指す地面 {
    /// @contract @purpose 指している地面の点。地面に当たらなければ無い。建物を置くコマンドの作り方が受ける形へ写す境界である。
    pub fn 地面の点(self) -> Option<チャンク中心から測った水平の位置> {
        match self {
            Self::指している(点) => Some(点),
            Self::地面に当たらない => None,
        }
    }

    /// @contract @explain 編集中のチャンクの地面を指しているか。地面に当たらないか、当たった点が編集中のチャンクの外(隣のチャンク)なら偽である。偽のとき、建物はチャンクの中心へ置かれる(`建物Command::try_置くコマンドを作る`)。
    pub fn 編集中のチャンクの地面を指すか(self, 編集中: 編集中のチャンク) -> bool {
        self.地面の点().is_some_and(|点| 点.チャンクの中か(編集中.範囲().区画割り().チャンクの一辺()))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum 選んでいる建物の有無 {
    選んでいる(建物の識別子),
    選んでいない,
}

impl M不変Data for 選んでいる建物の有無 {}
impl MValueObject for 選んでいる建物の有無 {}

impl 選んでいる建物の有無 {
    pub fn from選んでいる建物の識別子(識別子: Option<&建物の識別子>) -> Self {
        識別子.map_or(Self::選んでいない, |識別子| Self::選んでいる(識別子.clone()))
    }

    pub fn 選んでいる建物の識別子(&self) -> Option<&建物の識別子> {
        match self {
            Self::選んでいる(識別子) => Some(識別子),
            Self::選んでいない => None,
        }
    }
}

/// @proof コマンドにするためのParameterとは、パネルが求める操作を世界のファイルのコマンドにするために層6が揃える、編集中のチャンクと、視野の中心が指す地面と、選んでいる建物の有無の組のことである。
#[derive(Debug, Clone)]
pub struct コマンドにするためのParameter {
    編集中: 編集中のチャンク,
    視野の中心: 視野の中心が指す地面,
    選んでいる建物: 選んでいる建物の有無,
}

impl M不変Data for コマンドにするためのParameter {}
impl MParameter for コマンドにするためのParameter {}

impl コマンドにするためのParameter {
    pub fn new(編集中: 編集中のチャンク, 視野の中心: 視野の中心が指す地面, 選んでいる建物: 選んでいる建物の有無) -> Self {
        Self {
            編集中, 視野の中心, 選んでいる建物
        }
    }

    pub fn 編集中(&self) -> 編集中のチャンク {
        self.編集中
    }

    pub fn 視野の中心(&self) -> 視野の中心が指す地面 {
        self.視野の中心
    }

    pub fn 選んでいる建物(&self) -> &選んでいる建物の有無 {
        &self.選んでいる建物
    }
}
