//! @explain @purpose @see GPU資源の確保を1つの操作サービスへ集めた階層。バッファ・専用メモリ・画像・画像ビュー・サンプラー・
//! シェーダーモジュール・コマンドプールの確保は、どれも論理デバイスと物理デバイスのメモリ性質だけを材料に
//! するため、材料を保持する型を1つ立ててメソッドで公開する。
//!
//! 論理デバイスとメモリ性質を確保のたびに引数で受け取らないのは、確保を頼む側の署名にGPUの依存を運ばせないためである。
//! 借用で保持するのは、論理デバイスとメモリ性質の持ち主が`GPUの装置`(ウインドウの無い検査では`ウインドウなし実行GPU環境`)であり、確保係はその持ち主が生きている構築の局面だけ立てる道具だからである。
//! メモリ性質は持ち主が作るときに1回だけ読んで持つ。確保係を作ることは参照2つを並べるだけであり、Vulkanへ問い合わせない。
//!
//! 確保係が持つのは、Vulkanの物を1つずつ作るメソッドである。それらを組み合わせて作る資源型の組み立て(`フレームスロットごとのバッファ`など)は、その資源型が関連関数として持つ。資源型が増えても確保係のメソッドを増やさないためである。
//!
//! 参照: _doc/計画/ユビキタス言語/開発基盤/開発思想/確定した語.md「操作サービス」「資源型」

#[path = "allocator/buffer.rs"]
mod buffer;
#[path = "allocator/image.rs"]
mod image;
#[path = "allocator/sampler.rs"]
mod sampler;
#[path = "allocator/ウインドウなしの環境で書き換えるホスト可視バッファdef.rs"]
mod ウインドウなしの環境で書き換えるホスト可視バッファdef;
#[path = "allocator/コマンドプールの生成.rs"]
mod コマンドプールの生成;
#[path = "allocator/コンピュートパイプラインの生成.rs"]
mod コンピュートパイプラインの生成;
#[path = "allocator/シェーダーモジュールの生成.rs"]
mod シェーダーモジュールの生成;
#[path = "allocator/スロットごとのコマンドバッファと描画完了フェンスdef.rs"]
mod スロットごとのコマンドバッファと描画完了フェンスdef;
#[path = "allocator/フレームスロットごとのバッファdef.rs"]
mod フレームスロットごとのバッファdef;
#[path = "allocator/ホスト可視メモリへ書く断片def.rs"]
mod ホスト可視メモリへ書く断片def;
#[path = "allocator/メモリ区分.rs"]
mod メモリ区分;
#[path = "allocator/容量を広げるフレームスロットごとのバッファdef.rs"]
mod 容量を広げるフレームスロットごとのバッファdef;
#[path = "allocator/専用メモリの確保.rs"]
mod 専用メモリの確保;
#[path = "allocator/専用メモリ付きバッファdef.rs"]
mod 専用メモリ付きバッファdef;
#[path = "allocator/確保を巻き戻せる台帳def.rs"]
mod 確保を巻き戻せる台帳def;

use ash::vk;

use crate::vulkan::gpuデバイス::GPUデバイス;

pub(crate) use ウインドウなしの環境で書き換えるホスト可視バッファdef::ウインドウなしの環境で書き換えるホスト可視バッファ;
pub(crate) use スロットごとのコマンドバッファと描画完了フェンスdef::スロットごとのコマンドバッファと描画完了フェンス;
pub(crate) use フレームスロットごとのバッファdef::フレームスロットごとのバッファ;
pub(crate) use ホスト可視メモリへ書く断片def::ホスト可視メモリへ書く断片;
pub(crate) use 容量を広げるフレームスロットごとのバッファdef::容量を広げるフレームスロットごとのバッファ;
pub(crate) use 専用メモリ付きバッファdef::専用メモリ付きバッファ;
pub(crate) use 確保を巻き戻せる台帳def::確保を巻き戻せる台帳;

pub(crate) struct GPU資源の確保係<'デバイス> {
    device: &'デバイス GPUデバイス,
    メモリプロパティ: &'デバイス vk::PhysicalDeviceMemoryProperties,
}

impl<'デバイス> GPU資源の確保係<'デバイス> {
    pub(crate) fn new(device: &'デバイス GPUデバイス, メモリプロパティ: &'デバイス vk::PhysicalDeviceMemoryProperties) -> Self {
        Self { device, メモリプロパティ }
    }

    /// @explain @contract 確保以外のGPU操作(画像の生成・ディスクリプタの更新・コマンドバッファの割り当て・破棄)に使う論理デバイスを貸す。
    /// 返る参照が借りるのは元の`GPUの装置`であり、この確保係ではない。
    pub(crate) fn 論理デバイス(&self) -> &'デバイス GPUデバイス {
        self.device
    }
}
