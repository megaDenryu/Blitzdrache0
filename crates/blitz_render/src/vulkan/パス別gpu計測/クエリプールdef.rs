//! @explain パス別GPU計測用のタイムスタンプクエリプールと、その中のクエリ格納領域。進行中フレームごとに
//! 1プール確保し(判断30)、パス前後2発ぶんのパスのクエリと、フレームのGPU時間の2つのクエリの容量(`クエリ数上限`)を持つ。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::frame::record::布シミュレーションの1刻みのパス数;
use crate::vulkan::sync::進行中フレーム数;
use crate::フレーム描画入力def::布の進める刻み数;

/// @purpose @contract 布を除いてグラフが1フレームに持てるパス数の上限。エディターが完全な描き方のシーンビュー4つ(透視投影1つと平行投影3つ)を1つのウインドウへ並べ、
/// 共有のベイクと点光源の影を全部積むフレームの見積もりが収まる値にしてある。シーンビューはいくつでも開けるため、これを超えるフレームはありうる。超えたフレームはパス別の計測を諦める(`super::パスのクエリの割り当てdef`)。
pub(crate) const 布を除くパス数上限: u32 = 192;

/// @contract 布が1フレームに積むパス数の上限。シミュレーションの工程を進める刻み数ぶん繰り返し、頂点生成を描画機会ごとに1本積む。
const 布のパス数上限: u32 = 布シミュレーションの1刻みのパス数 * 布の進める刻み数::上限の本数() + 1;

/// @contract グラフが1フレームに持てるパス数の上限(クエリプール容量の元になる)。
pub(crate) const パス数上限: u32 = 布を除くパス数上限 + 布のパス数上限;

/// @explain パスの前後に書くクエリの数。プールの先頭からこの数までをパスのクエリに使う。
pub(crate) const パスのクエリの数: u32 = パス数上限 * 2;

/// @explain フレームのGPU時間を測る、グラフの積み始めに書くクエリの添字。パスのクエリの後ろに置き、パスのクエリと別にリセットする。
pub(crate) const フレームの始まりのクエリの添字: u32 = パスのクエリの数;

/// @explain フレームのGPU時間を測る、グラフの積み終わりに書くクエリの添字。
pub(crate) const フレームの終わりのクエリの添字: u32 = パスのクエリの数 + 1;

const クエリ数上限: u32 = パスのクエリの数 + 2;

/// @explain @purpose 積み始めに書く計測のクエリとは、計測が有効なフレームのコマンドバッファへ積み始めに書くクエリの選択のことである。どちらもパスのクエリをリセットして割り当てる。
/// フレームのGPU時間の2つのタイムスタンプは、フレームのGPU時間の記録を始めた実行だけが書く。記録しない実行がリセットと2つの書き込みを毎フレーム払わないためである。
#[derive(Debug, Clone, Copy)]
pub(crate) enum 積み始めに書く計測のクエリ {
    パスのクエリ(vk::QueryPool),                    // パスの前後のタイムスタンプだけを書く
    パスのクエリとフレームのgpu時間(vk::QueryPool), // パスの前後に加え、フレームのGPU時間の始まりと終わりを書く
}

pub(super) fn try_進行中フレーム別のタイムスタンプクエリプールを生成する(device: &ash::Device) -> Result<[vk::QueryPool; 進行中フレーム数], レンダラーError> {
    let mut プール一覧 = [vk::QueryPool::null(); 進行中フレーム数];
    for 添字 in 0..進行中フレーム数 {
        let create_info = vk::QueryPoolCreateInfo::default().query_type(vk::QueryType::TIMESTAMP).query_count(クエリ数上限);
        // @safety 安全性: deviceは生成済みで有効。
        match unsafe { device.create_query_pool(&create_info, None) } {
            Ok(pool) => プール一覧[添字] = pool,
            Err(エラー) => {
                // @safety 安全性: これまでに生成済みのプールはこのスコープの唯一の所有者で、以降使用しない。
                for &生成済み in &プール一覧[..添字] {
                    unsafe { device.destroy_query_pool(生成済み, None) };
                }
                return Err(エラー.into());
            }
        }
    }
    Ok(プール一覧)
}
