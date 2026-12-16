//! 配置情報の描き分け: 描画1回で1つの種類の配置情報を重ね描きへ足すときに、どの物を選んでいて縁取りを描くかと、どの物を通常の絵の代わりに仮の Transform で描くかの組。面を描くかは、配置情報の箱Listが箱ごとに控える。
//! 選んでいる物と仮の Transform で描く物を、同じ型の識別子2つで受けず役割の型で分ける。2つを取り違えて渡す組を型で作らせないためである。仮の Transform で描く物は、識別子と、その種類の型のままの Transform の組(`仮のtransformの物`)で持つ。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「ギズモ」の5。

use blitz_chunk_editing_core::配置情報のTransform;

use crate::箱の縁取り;

/// 仮のtransformの物とは、通常の絵の代わりに仮の Transform で描く物の識別子と、その種類の型のままの仮の Transform の組のことである。描画1回のあいだ識別子を借りる値であるため、設計解釈マーカーを付けない。
#[derive(Debug)]
pub struct 仮のtransformの物<'物, 識別子, 回転, 大きさ> {
    識別子: &'物 識別子,
    transform: 配置情報のTransform<回転, 大きさ>,
}

impl<識別子, 回転: Copy, 大きさ: Copy> Clone for 仮のtransformの物<'_, 識別子, 回転, 大きさ> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<識別子, 回転: Copy, 大きさ: Copy> Copy for 仮のtransformの物<'_, 識別子, 回転, 大きさ> {}

impl<'物, 識別子, 回転: Copy, 大きさ: Copy> 仮のtransformの物<'物, 識別子, 回転, 大きさ> {
    /// 仮の Transform で描く物の識別子と、仮の Transform から作る。
    pub fn new(識別子: &'物 識別子, transform: 配置情報のTransform<回転, 大きさ>) -> Self {
        Self { 識別子, transform }
    }

    /// 仮の Transform で描く物の識別子。
    pub fn 識別子(&self) -> &'物 識別子 {
        self.識別子
    }

    /// 仮の Transform。
    pub fn transform(&self) -> 配置情報のTransform<回転, 大きさ> {
        self.transform
    }
}

/// 配置情報の描き分けとは、1つの種類の配置情報のうち、選んでいる物(選んでいなければ無い)と、通常の絵の代わりに仮の Transform で描く物(無ければ無い)の組のことである。描画1回のあいだ識別子を借りる値であるため、設計解釈マーカーを付けない。
#[derive(Debug)]
pub struct 配置情報の描き分け<'物, 識別子, 回転, 大きさ> {
    選んでいる: Option<&'物 識別子>,
    仮のtransformで描く物: Option<仮のtransformの物<'物, 識別子, 回転, 大きさ>>,
}

impl<'物, 識別子: Ord, 回転: Copy, 大きさ: Copy> 配置情報の描き分け<'物, 識別子, 回転, 大きさ> {
    /// 選んでいる物と、仮の Transform で描く物から作る。
    pub fn new(選んでいる: Option<&'物 識別子>, 仮のtransformで描く物: Option<仮のtransformの物<'物, 識別子, 回転, 大きさ>>) -> Self {
        Self { 選んでいる, 仮のtransformで描く物 }
    }

    /// 識別子の物の箱に縁取りを描くか。選んでいる物なら描く。
    pub fn 縁取り(&self, 識別子: &識別子) -> 箱の縁取り {
        if self.選んでいる == Some(識別子) { 箱の縁取り::描く } else { 箱の縁取り::描かない }
    }

    /// 識別子の物を選んでいるか。
    pub fn 選んでいるか(&self, 識別子: &識別子) -> bool {
        self.選んでいる == Some(識別子)
    }

    /// 識別子の物を通常の絵で描くか。仮の Transform で描く物なら、通常の絵は描かない。
    pub fn 通常の絵で描くか(&self, 識別子: &識別子) -> bool {
        self.仮のtransformで描く物.is_none_or(|物| 物.識別子() != 識別子)
    }

    /// 通常の絵の代わりに仮の Transform で描く物。無ければ無い。
    pub fn 仮のtransformで描く物(&self) -> Option<仮のtransformの物<'物, 識別子, 回転, 大きさ>> {
        self.仮のtransformで描く物
    }
}
