//! @explain @purpose @contract UIテクスチャの登録・一部の書き換え・削除を管理する台帳(判断33)。IDごとに登録したテクスチャ(画像とセットと寸法)を保持する。
//!
//! 一部の書き換えはテクスチャを作り直さず、書き込み元へ預けて次にUIを描くフレームで画像の領域だけへ写す(`一部の書き換え`)。
//! 作り直し(寸法の違う登録)と削除で外したテクスチャは、`device_wait_idle`で待たずに破棄待ちへ預け、進行中のフレームが使い終えてから捨てる。
//! 外したテクスチャへの待っている書き換えは同時に捨てる。作り直した画像は登録の素材の全体から始まり、削除した画像はもう描かれないためである。

#[path = "registry/create.rs"]
mod create;
#[path = "registry/uiテクスチャの破棄待ちdef.rs"]
mod uiテクスチャの破棄待ちdef;
#[path = "registry/登録したuiテクスチャdef.rs"]
mod 登録したuiテクスチャdef;

use std::collections::HashMap;

use ash::vk;

use super::descriptor::UIテクスチャのディスクリプタ資源;
use super::一部の書き換え::{UIテクスチャの部分転送, 一部の書き換えの書き込み元, 転送待ちの一部の書き換え};
use crate::error::{UIテクスチャの一部の書き換えError, レンダラーError};
use crate::uiテクスチャの補間def::UIテクスチャの補間;
use crate::uiテクスチャ素材::UIテクスチャ素材;
use crate::uiテクスチャ識別子::UIテクスチャID;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::sync::描画完了を待ち終えたスロット;
use crate::vulkan::transfer::ステージング経由の転送係;
use uiテクスチャの破棄待ちdef::UIテクスチャの破棄待ち;

pub(crate) use 登録したuiテクスチャdef::登録したUIテクスチャ;

pub(crate) struct UIテクスチャ台帳 {
    ディスクリプタ資源: UIテクスチャのディスクリプタ資源,
    表: HashMap<UIテクスチャID, 登録したUIテクスチャ>,
    破棄待ち: UIテクスチャの破棄待ち,
    書き込み元: 一部の書き換えの書き込み元,
}

impl UIテクスチャ台帳 {
    pub(crate) fn layout(&self) -> vk::DescriptorSetLayout {
        self.ディスクリプタ資源.レイアウトのハンドル()
    }

    /// @explain テクスチャを新規登録、または既存IDを新しい内容で作り直す。描くときは補間に合うサンプラーで読む。作り直したときの古いテクスチャは破棄待ちへ預ける。
    pub(crate) fn try_反映する(&mut self, 転送係: ステージング経由の転送係<'_>, id: UIテクスチャID, 素材: &UIテクスチャ素材, 補間: UIテクスチャの補間) -> Result<(), レンダラーError> {
        let 新しいテクスチャ = 登録したUIテクスチャ::try_from素材(転送係, &mut self.ディスクリプタ資源, 素材, 補間)?;
        self.書き込み元.テクスチャの書き換えを捨てる(id);
        if let Some(古いテクスチャ) = self.表.insert(id, 新しいテクスチャ) {
            self.破棄待ち.預ける(古いテクスチャ);
        }
        Ok(())
    }

    /// @explain 登録したテクスチャの一部を書き換える。待ち行列へ積み、次にUIを描くフレームから、書き込み元の容量に収まるだけを受けた順に写す。
    pub(crate) fn try_一部の書き換えを積む(&mut self, 書き換え: 転送待ちの一部の書き換え) -> Result<(), レンダラーError> {
        let Some(登録) = self.表.get(&書き換え.テクスチャ()) else {
            return Err(UIテクスチャの一部の書き換えError::登録の無いテクスチャへの書き換え(書き換え.テクスチャ()).into());
        };
        書き換え.checkテクスチャの内側に収まること(登録.寸法())?;
        self.書き込み元.受け取る(書き換え);
        Ok(())
    }

    /// @explain 待っている書き換えのうち、次にUIを描くフレーム1つでは写しきれないものがあるか。真なら、そのフレームの後にも書き換えが残る。
    pub(crate) fn 次の1フレームで写しきれない書き換えがあるか(&self) -> bool {
        self.書き込み元.次の1フレームで写しきれないか()
    }

    /// @explain @contract 未登録IDへの呼び出しは無視する。外したテクスチャは破棄待ちへ預ける。
    pub(crate) fn 削除する(&mut self, id: UIテクスチャID) {
        self.書き込み元.テクスチャの書き換えを捨てる(id);
        if let Some(テクスチャ) = self.表.remove(&id) {
            self.破棄待ち.預ける(テクスチャ);
        }
    }

    /// @explain @contract 転送待ちの一部の書き換えをこのスロットの書き込み元へ写し、そのフレームのUIの描画パスより前に積む転送を返す。
    /// 前提: 返した転送は同じフレームで必ず積む。
    pub(crate) fn try_書き換えをスロットへ写す(
        &mut self, device: &ash::Device, 描画完了を待ち終えたスロット: &描画完了を待ち終えたスロット
    ) -> Result<Vec<UIテクスチャの部分転送>, レンダラーError> {
        self.書き込み元.try_スロットへ写す(device, 描画完了を待ち終えたスロット, &self.表)
    }

    /// @contract @coupled `id`に対応するディスクリプタセットを返す。未登録IDの解決は呼び出し側
    /// (blitz_app)がテクスチャデルタを描画データより先に反映する契約に反しており、
    /// プログラムのバグとしてpanicする。
    pub(crate) fn ディスクリプタセット(&self, id: UIテクスチャID) -> vk::DescriptorSet {
        self.表
            .get(&id)
            .map(登録したUIテクスチャ::セット)
            .unwrap_or_else(|| panic!("UIメッシュが未登録のUIテクスチャIDを参照した(テクスチャデルタの反映漏れ)"))
    }

    /// @contract 前提: 提示したフレーム1つにつきちょうど1回呼ぶ。
    pub(crate) fn update破棄待ち(&mut self, device: &GPUデバイス) {
        self.破棄待ち.update(device, &mut self.ディスクリプタ資源);
    }

    pub(crate) fn 破棄待ちの件数(&self) -> usize {
        self.破棄待ち.件数()
    }

    /// @contract 前提: 呼び出し元がGPUの全作業の完了を待っている。
    pub(crate) fn 破棄待ちを全て破棄する(&mut self, device: &GPUデバイス) {
        self.破棄待ち.全て破棄する(device, &mut self.ディスクリプタ資源);
    }

    /// @contract 前提: 呼び出し元がGPUの全作業の完了を待っている。
    pub(crate) fn 破棄する(&mut self, device: &GPUデバイス) {
        self.破棄待ちを全て破棄する(device);
        for テクスチャ in self.表.values() {
            テクスチャ.破棄する(device, &mut self.ディスクリプタ資源);
        }
        self.書き込み元.破棄する(device);
        self.ディスクリプタ資源.破棄する(device);
    }
}
