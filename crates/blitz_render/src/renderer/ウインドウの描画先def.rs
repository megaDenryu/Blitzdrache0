//! ウインドウの描画先。レンダラーが1つのOSのウインドウへ絵を出すために、そのウインドウだけのために持つ資源のまとまりであり、描画面・スワップチェーンと提示同期(`提示`)・画像の取得の待ち合わせ(`取得同期`)・UIの頂点を持つ。
//! GPUの装置・パイプライン・UIのテクスチャはすべてのウインドウで共有するため、この型は持たずにレンダラーから借りる(参照: `_doc/設計/レンダラーとアプリのウインドウのAPI.md`「資源の持ち主を3つに分ける」)。
//!
//! 4つを1つの型が持つのは、ウインドウを作るときに揃って作り、ウインドウを消すときに揃って消すためである。描画面はスワップチェーンを作り直す材料であり、取得セマフォとUIの頂点はウインドウが増えるとその数だけ要る。
//! 取得セマフォは取得した画像の値(`取得済み提示`)に載せて送信へ渡すため、送信の側は取得セマフォをどのウインドウから読むかを知らない。
//! 1フレームの描画で、このウインドウの視点ごとにシーンを描く矩形を確定する段(`try_視点ごとにシーンを描く矩形を確定する`)もこの型が持つ。どれか1つの視点の矩形が提示画像に収まらないならウインドウごと見送るという判断が、このウインドウの提示の状況だけで決まるためである。視点ごとの中間画像の合わせ込みは、引数で受ける視点の側が行う。
//! 注意: ハンドルの元は描画面の中にあり、`破棄する`の後、この値が捨てられるときに手放される。そのため、サーフェスの破棄より先にウインドウが消えることは無い。

use std::ops::ControlFlow;

use super::presentation::{取得済み提示, 描画の始まりに行うこと, 描画許可, 提示};
use super::一フレームの描画::描くウインドウdef::この描画での3dの絵def::残しておいた絵を使えるフレームか;
use super::一フレームの描画::描くウインドウdef::描く視点;
use super::借りた視点ごとの描画資源の置き場def::借りた視点ごとの描画資源の置き場;
use super::視点ごとの描画資源の表def::描き方ごとの確かめた位置;
use super::提示資源::退役した提示資源;
use crate::error::レンダラーError;
use crate::extent::{ウィンドウ寸法, シーンを描く矩形, シーンを描く矩形の確定の結末, 提示の寸法, 非ゼロ寸法};
use crate::ui描画データ::UI描画データ;
use crate::vulkan;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::gpuの装置::GPUの装置;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::readback::読み戻し対象;
use crate::vulkan::surface::ウィンドウに結び付く描画面;
use crate::vulkan::sync::{フレームスロット添字, 取得同期};
use crate::vulkan::ui::{UIジオメトリバッファ, UIリソース};
use crate::フレーム描画入力def::並べる視点ごとの入力;
use crate::描画結果def::見送り理由;
use crate::提示の方式def::提示の方式;

pub(in crate::renderer) struct ウインドウの描画先 {
    描画面: ウィンドウに結び付く描画面,
    提示: 提示,
    取得同期: 取得同期,
    uiの頂点: UIジオメトリバッファ, // このウインドウのUIのメッシュを進行中フレームのスロットごとに置く頂点とインデックスのバッファ
}

impl ウインドウの描画先 {
    /// 描画面を受け取り、スワップチェーンと取得セマフォを作る。途中で失敗したら、作ったものと受け取った描画面を破棄してから返す。
    pub(in crate::renderer) fn try_new(装置: &GPUの装置, 描画面: ウィンドウに結び付く描画面, 要求寸法: ウィンドウ寸法, 提示の方式: 提示の方式) -> Result<Self, レンダラーError> {
        let 提示 = match 提示::try_new(装置, &描画面, 要求寸法, 提示の方式) {
            Ok(値) => 値,
            Err(誤り) => {
                描画面.破棄する();
                return Err(誤り);
            }
        };
        match 取得同期::try_new(装置.device()) {
            Ok(取得同期) => Ok(Self {
                描画面,
                提示,
                取得同期,
                uiの頂点: UIジオメトリバッファ::new(),
            }),
            Err(誤り) => {
                提示.破棄する(装置.device(), 装置.swapchain_loader());
                描画面.破棄する();
                Err(誤り)
            }
        }
    }

    pub(in crate::renderer) fn try_on描画の始まり(&mut self, 読み戻し要求: Option<読み戻し対象>) -> Result<描画の始まりに行うこと, レンダラーError> {
        self.提示.try_on描画の始まり(読み戻し要求)
    }

    pub(in crate::renderer) fn 描画許可(&self) -> Option<描画許可<'_>> {
        self.提示.描画許可()
    }

    pub(in crate::renderer) fn on寸法変更(&mut self, 寸法: ウィンドウ寸法) {
        self.提示.on寸法変更(寸法);
    }

    pub(in crate::renderer) fn try_onシーンを描く矩形の確定(&mut self, 結末: シーンを描く矩形の確定の結末) -> Result<ControlFlow<見送り理由, シーンを描く矩形>, レンダラーError> {
        self.提示.try_onシーンを描く矩形の確定(結末)
    }

    /// このウインドウの視点ごとにシーンを描く矩形を確定し、視点の側にその視点の中間画像を合わせさせて3Dの絵の扱いを判定させ、`描く視点一覧`へ積む。どれか1つでも見送るなら、このウインドウを見送る。
    /// 視点を持たないウインドウは、提示の寸法がいくつでも描けるため、同じ要求寸法で揃わない描画の連続を断つ。
    pub(in crate::renderer) fn try_視点ごとにシーンを描く矩形を確定する(
        &mut self,
        視点の並び: &[並べる視点ごとの入力<'_>],
        位置一覧: &[描き方ごとの確かめた位置],
        フレーム: 残しておいた絵を使えるフレームか,
        視点の側: &mut 借りた視点ごとの描画資源の置き場<'_>,
        mut 描く視点一覧: Vec<描く視点>,
    ) -> Result<ControlFlow<見送り理由, Vec<描く視点>>, レンダラーError> {
        if 視点の並び.is_empty() {
            self.揃わない描画の連続を断つ();
        }
        for (視点, 位置) in 視点の並び.iter().zip(位置一覧) {
            let 確定の結末 = 視点.寸法を決めたシーンを描く場所().try_矩形を確定する(self.寸法(), 視点の側.フレーム構成)?;
            let 矩形 = match self.try_onシーンを描く矩形の確定(確定の結末)? {
                ControlFlow::Continue(矩形) => 矩形,
                ControlFlow::Break(理由) => return Ok(ControlFlow::Break(理由)),
            };
            let 提示画像が複写に対応するか = self.描画許可().is_some_and(|許可| 許可.残しておいた絵の複写に対応());
            描く視点一覧.push(視点の側.try_中間画像を合わせて3dの絵の扱いを判定する(*位置, 矩形, 視点, 提示画像が複写に対応するか, フレーム)?);
        }
        Ok(ControlFlow::Continue(描く視点一覧))
    }

    /// このウインドウのスワップチェーンから次の画像を、このウインドウのそのスロットの取得セマフォで取得する。
    pub(in crate::renderer) fn try_次の画像を取得する(&mut self, 装置: &GPUの装置, スロット: フレームスロット添字) -> Result<Option<取得済み提示>, レンダラーError> {
        self.提示.try_次の画像を取得する(装置, self.取得同期.取得セマフォ(スロット))
    }

    pub(in crate::renderer) fn on提示した(&mut self, 劣化: bool) {
        self.提示.on提示した(劣化);
    }

    pub(in crate::renderer) fn 揃わない描画の連続を断つ(&mut self) {
        self.提示.揃わない描画の連続を断つ();
    }

    pub(in crate::renderer) fn 寸法(&self) -> 提示の寸法 {
        self.提示.寸法()
    }

    pub(in crate::renderer) fn 画像形式(&self) -> ash::vk::Format {
        self.提示.画像形式()
    }

    /// 生成のときに受けた提示の方式。
    pub(in crate::renderer) fn 提示の方式(&self) -> 提示の方式 {
        self.提示.提示の方式()
    }

    /// スワップチェーンを要求寸法で作り直し、退役させた古いスワップチェーンと提示同期を返す。GPUの全作業の完了は待たない。呼び出し元は返した資源を破棄待ちの列へ預ける。
    pub(in crate::renderer) fn try_作り直す(&mut self, 装置: &GPUの装置, 要求寸法: 非ゼロ寸法) -> Result<退役した提示資源, レンダラーError> {
        self.提示.try_作り直す(装置, &self.描画面, 要求寸法)
    }

    /// このウインドウのUIを、共有のUIのテクスチャとパイプラインと、このウインドウのUIの頂点と提示の寸法で組み立てる。
    /// 前提: このスロットの描画完了フェンスは待機済みであり、`Some`を返したフレームは必ずUIのパスを積む。
    pub(in crate::renderer) fn try_ui描画入力を組み立てる(
        &mut self,
        ui一式: &mut UIリソース,
        確保係: &GPU資源の確保係<'_>,
        スロット: フレームスロット添字,
        データ: Option<&UI描画データ>,
    ) -> Result<Option<vulkan::frame::UI描画入力>, レンダラーError> {
        ui一式.try_ui描画入力を組み立てる(確保係, &mut self.uiの頂点, スロット, データ, self.提示.寸法().to_vulkanの範囲())
    }

    /// UIの頂点・取得セマフォ・スワップチェーンと提示同期・描画面の順に破棄する。描画面はそこから作ったスワップチェーンより後に破棄する。
    /// 前提: 呼び出し元は、このウインドウの描画先を使った送信と提示がGPUで終わったことを保証する(全作業の完了待ちか、破棄待ちの列の提示の回数による)。装置の論理デバイスとinstanceはまだ破棄していない。
    pub(in crate::renderer) fn 破棄する(&self, device: &GPUデバイス, swapchain_loader: &ash::khr::swapchain::Device) {
        self.uiの頂点.破棄する(device);
        self.取得同期.破棄する(device);
        self.提示.破棄する(device, swapchain_loader);
        self.描画面.破棄する();
    }
}
