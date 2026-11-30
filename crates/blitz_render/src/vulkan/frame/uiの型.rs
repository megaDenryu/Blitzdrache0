//! 開発用UI(egui)1フレームぶんの入力。1つのサブシステムの描画契約だけを持つため、布の入力と同じく専用ファイルへ置く。

use ash::vk;

use crate::vulkan::ui::一部の書き換え::UIテクスチャの部分転送;
use crate::vulkan::ui::置くUIメッシュの転送;

/// 開発用UI(egui)1フレームぶんの入力。呼び出し元(renderer層)が今フレームのメッシュ列を描く順の描画項目へ並べ、
/// このフレームのバッファへ写すメッシュを書き込み済みで、そのバッファの束縛と描画項目の並びを渡す(判断33・34)。
pub(crate) struct UI描画入力 {
    pub(crate) pipeline: vk::Pipeline,
    pub(crate) layout: vk::PipelineLayout,
    pub(crate) このフレームのバッファの束縛: Option<UIメッシュのバッファの束縛>, // どの項目もGPUに置いたメッシュを読むフレームは`None`である
    pub(crate) 項目一覧: Vec<UI描画項目>,
    pub(crate) 部分転送: Vec<UIテクスチャの部分転送>, // UIの描画パスより前に写すテクスチャの部分の書き換え。書き換えないフレームは空である
    pub(crate) メッシュの転送: Vec<置くUIメッシュの転送>, // UIの描画パスより前に、このフレームから置く使い回すUIメッシュをGPUのメモリーへ写す転送。置かないフレームは空である
}

impl UI描画入力 {
    /// 項目が読むバッファの束縛。
    /// 前提: `このフレームのバッファ`を読む項目があるフレームは、組み立てがこのフレームのバッファへ書き込み、束縛を`Some`にしている。
    pub(crate) fn 項目のバッファの束縛(&self, 項目: &UI描画項目) -> UIメッシュのバッファの束縛 {
        match 項目.読む所 {
            UIメッシュを読む所::このフレームのバッファ => self
                .このフレームのバッファの束縛
                .unwrap_or_else(|| panic!("このフレームのバッファを読むUIの描画項目があるのに、このフレームのバッファへ書き込んでいない(組み立ての不変条件が破れた)")),
            UIメッシュを読む所::置いたバッファ(束縛) => 束縛,
        }
    }
}

/// UIメッシュ1つぶんの描画項目: 頂点とインデックスを読むバッファと、その中での要素ずらし量(`cmd_draw_indexed`のfirst_index/vertex_offset)と、テクスチャ・シザー矩形。
pub(crate) struct UI描画項目 {
    pub(crate) 読む所: UIメッシュを読む所,
    pub(crate) 頂点要素ずらし量: i32,
    pub(crate) インデックス要素ずらし量: u32,
    pub(crate) インデックス数: u32,
    pub(crate) ディスクリプタセット: vk::DescriptorSet,
    pub(crate) シザー: vk::Rect2D,
}

/// 描画項目が頂点とインデックスを読むバッファ。このフレームのバッファはそのフレームの描画項目が共有して読み、置いたバッファは使い回すUIメッシュ1つが持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UIメッシュを読む所 {
    このフレームのバッファ,
    置いたバッファ(UIメッシュのバッファの束縛),
}

/// 描く前に束縛する、頂点のバッファとインデックスのバッファと、インデックスのバッファの中でインデックスが始まるバイトの位置の組。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UIメッシュのバッファの束縛 {
    pub(crate) 頂点のバッファ: vk::Buffer,
    pub(crate) インデックスのバッファ: vk::Buffer,
    pub(crate) インデックスの開始位置: vk::DeviceSize,
}
