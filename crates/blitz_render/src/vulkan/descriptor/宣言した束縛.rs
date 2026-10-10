//! 1つのセットが宣言する束縛の並び。束縛番号と記述子の種別の対を並び順に持ち、セットレイアウトの宣言・
//! プールの内訳・現物の書き込み先の3つを同じ並びから配る。
//!
//! 3つを1つの並びから配るのは、番号と種別が3箇所で別々に書かれると食い違うためである。レイアウトが宣言した種別と
//! 書き込みが指定した種別が違えば、検証層がその場で落とす。プールの内訳が足りなければ割り当てが失敗する。
//!
//! 役割ごとに型を分けたシーンの4セット(`照明問い合わせのセット`等)と違い、これは1つのサブシステムが自分だけで使うセットのための
//! 器である。書ける番号がそのサブシステム自身の宣言に限られるため、低水準の書き込み先を木の外へ出さずに済む。
//!
//! 注意: 宣言から作ったセットレイアウト(`宣言から作ったセットレイアウトdef`)と、そのレイアウトから割り当てたセット(`宣言から割り当てたセットdef`)を経なければ
//! 書き込み先を作れない。生の`vk::DescriptorSet`を受け取る口を1つも持たないのは、別の宣言で割り当てたセットを
//! この宣言の書き込み先へ包む呼び出しを、型検査で成立させないためである。

#[path = "宣言した束縛/宣言から作ったセットレイアウトdef.rs"]
mod 宣言から作ったセットレイアウトdef;
#[path = "宣言した束縛/宣言から割り当てたセットdef.rs"]
mod 宣言から割り当てたセットdef;
#[path = "宣言した束縛/宣言どおりに結ぶ書き込み先def.rs"]
mod 宣言どおりに結ぶ書き込み先def;
#[path = "宣言した束縛/結ぶ現物def.rs"]
mod 結ぶ現物def;

use ash::vk;

use super::束縛番号;
pub(crate) use 宣言から作ったセットレイアウトdef::宣言から作ったセットレイアウト;
pub(crate) use 宣言から割り当てたセットdef::宣言から割り当てたセット;
pub(crate) use 宣言どおりに結ぶ書き込み先def::宣言どおりに結ぶ書き込み先;
pub(crate) use 結ぶ現物def::結ぶ現物;

use crate::error::レンダラーError;

/// 束縛1本の宣言。番号・記述子の種別・その束縛を読むシェーダーの段の3つで1つの契約になる。
pub(crate) type 束縛1本の宣言 = (束縛番号, vk::DescriptorType, vk::ShaderStageFlags);

#[derive(Clone, Copy)]
pub(crate) struct 宣言した束縛List<const 本数: usize> {
    並び: [束縛1本の宣言; 本数],
}

impl<const 本数: usize> 宣言した束縛List<本数> {
    pub(crate) const fn new(並び: [束縛1本の宣言; 本数]) -> Self {
        Self { 並び }
    }

    /// この宣言そのものをセットレイアウトとして確保する。以降の割り当ても書き込みも、返るレイアウトから始まる。
    pub(crate) fn try_セットレイアウトを確保する(&self, device: &ash::Device) -> Result<宣言から作ったセットレイアウト<本数>, レンダラーError> {
        宣言から作ったセットレイアウト::try_確保する(device, *self)
    }

    /// セットレイアウトの生成へ渡す束縛の並び。要素数はどれも1であり、配列の束縛はこの器を通らない。
    pub(super) fn セットレイアウトの宣言(&self) -> [vk::DescriptorSetLayoutBinding<'static>; 本数] {
        self.並び
            .map(|(番号, 種別, 段)| vk::DescriptorSetLayoutBinding::default().binding(番号.gpu境界値()).descriptor_type(種別).descriptor_count(1).stage_flags(段))
    }

    /// プールの生成へ渡す内訳。同じ宣言のセットを`セット数`枚配れるだけの数を種別ごとに数える。
    pub(crate) fn プールの内訳(&self, セット数: u32) -> [vk::DescriptorPoolSize; 本数] {
        self.並び.map(|(_, 種別, _)| vk::DescriptorPoolSize::default().ty(種別).descriptor_count(セット数))
    }

    pub(super) const fn 位置の束縛(&self, 位置: usize) -> 束縛1本の宣言 {
        self.並び[位置]
    }
}
