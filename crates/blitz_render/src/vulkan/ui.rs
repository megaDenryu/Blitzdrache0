//! @explain @purpose @see @contract 開発用UI(egui)描画の資源: すべてのウインドウが共有するテクスチャ台帳・ディスクリプタ・パイプライン。
//! フレームごとのジオメトリバッファ(`UIジオメトリバッファ`)はウインドウごとに要るため、ウインドウの描画先が持ち、組み立てのたびにこの型へ貸す。
//! 常に生成し(F3トグルはblitz_app側の実行有無で表現)、`フレーム描画入力::UI描画`が`None`の間はグラフへパスを積まない(`_doc/開発スレッド/開発スレッド_2026-07-20_M0実装.md` の判断33・34)。
//! テクスチャの一部の書き換えは作り直さずに画像の領域だけへ写す(`一部の書き換え`)。
//! 描画をまたいで同じ`Arc`で来る使い回すUIメッシュは、全部のウインドウで共有する`使い回すUIメッシュのGPU配置係`でGPUメモリに配置したまま管理し、レンダラーが描画に使う。
//! 毎フレームのUI描画入力の組み立てはこの型が行い、メッシュのlistを描く順の描画項目にすることは`merge`に委ねる。

#[path = "ui/descriptor.rs"]
mod descriptor;
#[path = "ui/geometry.rs"]
mod geometry;
#[path = "ui/merge.rs"]
mod merge;
#[path = "ui/pipeline.rs"]
mod pipeline;
#[path = "ui/registry.rs"]
mod registry;
#[path = "ui/texture.rs"]
mod texture;
#[path = "ui/ui描画項目と転送の組み立て結果def.rs"]
mod ui描画項目と転送の組み立て結果def;
#[path = "ui/一部の書き換え.rs"]
pub(crate) mod 一部の書き換え;
#[path = "ui/使い回すuiメッシュのgpu転送def.rs"]
mod 使い回すuiメッシュのgpu転送def;
#[path = "ui/使い回すuiメッシュのgpu配置係def.rs"]
mod 使い回すuiメッシュのgpu配置係def;

pub(crate) use geometry::UIジオメトリバッファ;
pub(crate) use 使い回すuiメッシュのgpu転送def::{使い回すUIメッシュのGPU転送, 使い回すuiメッシュのgpu転送を積む};

use ash::vk;

use crate::error::レンダラーError;
use crate::uiテクスチャの補間def::UIテクスチャの補間;
use crate::uiテクスチャ素材::{UIテクスチャの書き込み位置, UIテクスチャ素材};
use crate::uiテクスチャ識別子::UIテクスチャID;
use crate::ui描画データ::UI描画データ;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::frame::UI描画入力;
use crate::vulkan::gpuの装置::GPUの装置;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::sync::描画完了を待ち終えたスロット;
use crate::vulkan::transfer::ステージング経由の転送係;
use crate::シェーダーの組::シェーダー;

/// @purpose @contract 提示が止まっている間に溜めてよい、外したテクスチャの破棄待ちの件数。外したテクスチャの画像とセットがGPUメモリを持ち続け、提示が止まっている間は際限なく増えるため、この件数で解放する。
const 見送り中に溜めてよい破棄待ちの上限: usize = 8;

pub(crate) struct UIリソース {
    テクスチャ台帳: registry::UIテクスチャ台帳,
    pipeline: pipeline::UIパイプライン,
    使い回すメッシュのgpu配置係: 使い回すuiメッシュのgpu配置係def::使い回すUIメッシュのGPU配置係,
}

impl UIリソース {
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, カラー形式: vk::Format, シェーダー: &シェーダー) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let mut テクスチャ台帳 = registry::UIテクスチャ台帳::try_new(確保係)?;
        let pipeline = match pipeline::UIパイプライン::try_new(確保係, カラー形式, テクスチャ台帳.layout(), シェーダー) {
            Ok(pipeline) => pipeline,
            Err(エラー) => {
                テクスチャ台帳.破棄する(device);
                return Err(エラー);
            }
        };
        Ok(Self {
            テクスチャ台帳,
            pipeline,
            使い回すメッシュのgpu配置係: 使い回すuiメッシュのgpu配置係def::使い回すUIメッシュのGPU配置係::new(),
        })
    }

    pub(crate) fn try_テクスチャを反映する(&mut self, 転送係: ステージング経由の転送係<'_>, id: UIテクスチャID, 素材: &UIテクスチャ素材, 補間: UIテクスチャの補間) -> Result<(), レンダラーError> {
        self.テクスチャ台帳.try_反映する(転送係, id, 素材, 補間)
    }

    /// @explain 登録したテクスチャの一部を、作り直さずに書き換える。次にUIを描くフレームから、書き込み元の容量に収まるだけを受けた順に写す。
    pub(crate) fn try_テクスチャの一部を書き換える(&mut self, id: UIテクスチャID, 位置: UIテクスチャの書き込み位置, 素材: UIテクスチャ素材) -> Result<(), レンダラーError> {
        self.テクスチャ台帳.try_一部の書き換えを積む(一部の書き換え::転送待ちの一部の書き換え::new(id, 位置, 素材))
    }

    pub(crate) fn 次の1フレームで写しきれない書き換えがあるか(&self) -> bool {
        self.テクスチャ台帳.次の1フレームで写しきれない書き換えがあるか()
    }

    pub(crate) fn テクスチャを削除する(&mut self, id: UIテクスチャID) {
        self.テクスチャ台帳.削除する(id);
    }

    /// @explain @contract @purpose `データ`が`None`、または有効なメッシュ(頂点・インデックスとも非空)が1つも無ければ`None`を返し、UIパス自体をグラフへ積ませない。
    /// 有効なメッシュがあれば、描く順の描画項目にし、このフレームのバッファへコピーするメッシュを、描画対象ウインドウのUIジオメトリバッファへ書き込む。
    /// このフレームからGPUメモリに配置する使い回すUIメッシュと、待っているテクスチャの一部の書き換えは、転送元へ写して、UIの描画パスより前に積む転送として入力へ載せる。
    /// UIのパスを積まないフレームは書き換えを写さずに待たせる。写した転送を積まずに捨てると書き換えが失われるためである。
    /// 前提: `Some`を返したフレームは必ずUIのパスを積む。配置すると決めたメッシュの転送を積まないと、配置済みのバッファが中身を持たないまま描かれる。
    pub(crate) fn try_ui描画入力を組み立てる(
        &mut self,
        確保係: &GPU資源の確保係<'_>,
        ジオメトリ: &mut UIジオメトリバッファ,
        描画完了を待ち終えたスロット: &描画完了を待ち終えたスロット,
        データ: Option<&UI描画データ>,
        提示の寸法: vk::Extent2D,
    ) -> Result<Option<UI描画入力>, レンダラーError> {
        let Some(データ) = データ else { return Ok(None) };
        let mut 有効一覧 = データ.メッシュ一覧.iter().filter(|メッシュ| merge::有効なメッシュか(メッシュ)).peekable();
        if 有効一覧.peek().is_none() {
            return Ok(None);
        }
        let 組み立て結果 = merge::try_描く順に並べる(&self.テクスチャ台帳, &mut self.使い回すメッシュのgpu配置係, 確保係, 有効一覧, 提示の寸法)?;
        let このフレームのバッファの束縛 = ジオメトリ.try_書き込む(確保係, 描画完了を待ち終えたスロット, 組み立て結果.このフレームのバッファ用の頂点list(), 組み立て結果.このフレームのバッファ用のインデックスlist())?;
        let 使い回すメッシュのgpu転送 = self.使い回すメッシュのgpu配置係.try_gpuへ送るメッシュの転送を作る(確保係, 組み立て結果.gpuへ送るメッシュlist())?;
        let 部分転送 = self.テクスチャ台帳.try_書き換えをスロットへ写す(確保係.論理デバイス(), 描画完了を待ち終えたスロット)?;
        Ok(Some(UI描画入力 {
            pipeline: self.pipeline.handle,
            layout: self.pipeline.layout,
            このフレームのバッファの束縛,
            項目一覧: 組み立て結果.into項目list(),
            部分転送,
            使い回すメッシュのgpu転送,
        }))
    }

    /// @contract 前提: 提示したフレーム1つにつきちょうど1回呼ぶ。作り直しと削除で外したテクスチャと、そのフレームで描かなかった使い回すUIメッシュを配置していたバッファのうち、進行中のフレームが使い終えたものを捨てる。
    pub(crate) fn update破棄待ち(&mut self, device: &GPUデバイス) {
        self.テクスチャ台帳.update破棄待ち(device);
        self.使い回すメッシュのgpu配置係.update破棄待ち(device);
    }

    /// @explain @purpose 見送ったフレームを受ける。提示が止まって破棄待ちを進められない間に、外したテクスチャが溜めてよい上限まで溜まったら、
    /// GPUの全作業の完了を待ってすべて捨てる。GPUの全作業の完了を待つのは描画が進んでいない見送りのフレームだけである。
    /// 使い回すUIメッシュの破棄待ちは、提示したフレームの後にしか増えないため上限の判断に数えず、完了を待ったときに一緒に捨てる。
    pub(crate) fn try_on見送ったフレーム(&mut self, 装置: &GPUの装置) -> Result<(), レンダラーError> {
        if self.テクスチャ台帳.破棄待ちの件数() < 見送り中に溜めてよい破棄待ちの上限 {
            return Ok(());
        }
        装置.try_gpuの全作業完了を待つ()?;
        self.テクスチャ台帳.破棄待ちを全て破棄する(装置.device());
        self.使い回すメッシュのgpu配置係.破棄待ちを全て破棄する(装置.device());
        Ok(())
    }

    pub(crate) fn 破棄する(&mut self, device: &GPUデバイス) {
        self.pipeline.破棄する(device);
        self.テクスチャ台帳.破棄する(device);
        self.使い回すメッシュのgpu配置係.破棄する(device);
    }
}
