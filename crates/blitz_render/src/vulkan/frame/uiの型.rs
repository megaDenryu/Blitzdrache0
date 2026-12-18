//! @explain @purpose 開発用UI(egui)1フレームぶんの入力。1つのサブシステムの描画契約だけを持つため、布の入力と同じく専用ファイルへ置く。

use ash::vk;

use crate::vulkan::ui::一部の書き換え::UIテクスチャの部分転送;
use crate::vulkan::ui::使い回すUIメッシュのGPU転送;

/// @explain @see 開発用UI(egui)1フレームぶんの入力。呼び出し元(renderer層)が今フレームのメッシュのlistを描く順の描画項目にし、
/// このフレームのバッファへコピーするメッシュを書き込み済みで、そのバッファの束縛と描画項目のlistを渡す(`_doc/開発スレッド/開発スレッド_2026-07-20_M0実装.md` の判断33・34)。
pub(crate) struct UI描画入力 {
    pub(crate) pipeline: vk::Pipeline,
    pub(crate) layout: vk::PipelineLayout,
    pub(crate) このフレームのバッファの束縛: Option<UIメッシュのバッファの束縛>, // どの項目もGPUメモリに配置済みのメッシュを読むフレームは`None`である
    pub(crate) 項目一覧: Vec<UI描画項目>,
    pub(crate) 部分転送: Vec<UIテクスチャの部分転送>,                       // UIの描画パスより前に写すテクスチャの部分の書き換え。書き換えないフレームは空である
    pub(crate) 使い回すメッシュのgpu転送: Vec<使い回すUIメッシュのGPU転送>, // UIの描画パスより前に、このフレームからGPUメモリに配置する使い回すUIメッシュをコピーする転送。配置しないフレームは空である
}

impl UI描画入力 {
    /// @explain @contract 項目が読むバッファの束縛。
    /// 前提: `このフレームのバッファ`を読む項目があるフレームは、組み立てがこのフレームのバッファへ書き込み、束縛を`Some`にしている。
    pub(crate) fn 項目のバッファの束縛(&self, 項目: &UI描画項目) -> UIメッシュのバッファの束縛 {
        match 項目.読み込み元 {
            UIメッシュの読み込み元バッファ::このフレームのバッファ => self
                .このフレームのバッファの束縛
                .unwrap_or_else(|| panic!("このフレームのバッファを読むUIの描画項目があるのに、このフレームのバッファへ書き込んでいない(組み立ての不変条件が破れた)")),
            UIメッシュの読み込み元バッファ::配置済みのバッファ(束縛) => 束縛,
        }
    }
}

/// @explain UIメッシュ1つぶんの描画項目: 頂点とインデックスを読むバッファと、その中で読み始める先頭の頂点とインデックスの番号(`cmd_draw_indexed`のvertex_offset/first_index)と、テクスチャ・シザー矩形。
pub(crate) struct UI描画項目 {
    pub(crate) 読み込み元: UIメッシュの読み込み元バッファ,
    pub(crate) 先頭頂点の番号: i32,
    pub(crate) 先頭インデックスの番号: u32,
    pub(crate) インデックス数: u32,
    pub(crate) ディスクリプタセット: vk::DescriptorSet,
    pub(crate) シザー: vk::Rect2D,
}

/// @explain 描画項目が頂点とインデックスを読み込むバッファ。このフレームのバッファはそのフレームの描画項目が共有して読み、配置済みのバッファは使い回すUIメッシュ1つが持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UIメッシュの読み込み元バッファ {
    このフレームのバッファ,
    配置済みのバッファ(UIメッシュのバッファの束縛),
}

/// @explain 描く前に束縛する、頂点のバッファとインデックスのバッファと、インデックスのバッファの中でインデックスが始まるバイトの位置の組。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UIメッシュのバッファの束縛 {
    pub(crate) 頂点のバッファ: vk::Buffer,
    pub(crate) インデックスのバッファ: vk::Buffer,
    pub(crate) インデックスの開始バイト位置: vk::DeviceSize,
}
