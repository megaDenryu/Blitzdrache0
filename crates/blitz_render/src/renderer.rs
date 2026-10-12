//! blitz_render の公開ファサード。Vulkanの全リソースをここに集約し、生成から破棄までのライフサイクルを一元管理する。参照: CLAUDE.md「unsafe の規律」「封じ込め」。ash型は一切ここから公開しない。

#[path = "renderer/chunk_bundle.rs"]
mod chunk_bundle;
#[path = "renderer/destroy.rs"]
mod destroy;
#[path = "renderer/draw_dispatch.rs"]
mod draw_dispatch;
#[path = "renderer/frame_dispatch_inputs.rs"]
mod frame_dispatch_inputs;
#[path = "renderer/generate.rs"]
mod generate;
#[path = "renderer/injection.rs"]
mod injection;
#[path = "renderer/presentation.rs"]
mod presentation;
#[path = "renderer/queries.rs"]
mod queries;
#[path = "renderer/reconstruct.rs"]
mod reconstruct;
#[path = "renderer/ui_dispatch.rs"]
mod ui_dispatch;
#[path = "renderer/uiテクスチャ.rs"]
mod uiテクスチャ;
#[path = "renderer/ウィンドウのハンドルの元def.rs"]
mod ウィンドウのハンドルの元def;
#[path = "renderer/ウインドウの描画先def.rs"]
mod ウインドウの描画先def;
#[path = "renderer/シェーダーの差し替え.rs"]
mod シェーダーの差し替え;
#[path = "renderer/シェーダー定数の書き込み.rs"]
mod シェーダー定数の書き込み;
#[path = "renderer/シーンの描画寸法の中間画像def.rs"]
mod シーンの描画寸法の中間画像def;
#[path = "renderer/ビュー定数の書き込み.rs"]
mod ビュー定数の書き込み;
#[path = "renderer/フレーム進行def.rs"]
mod フレーム進行def;
#[path = "renderer/ベンチ計測の有効化.rs"]
mod ベンチ計測の有効化;
#[path = "renderer/一フレームの描画.rs"]
mod 一フレームの描画;
#[path = "renderer/任意入力の材料.rs"]
mod 任意入力の材料;
#[path = "renderer/多段影定数の書き込み.rs"]
mod 多段影定数の書き込み;
#[path = "renderer/布の読み戻し.rs"]
mod 布の読み戻し;
#[path = "renderer/描画の計測def.rs"]
mod 描画の計測def;
#[path = "renderer/描画先構成def.rs"]
mod 描画先構成def;
#[path = "renderer/描画対象の書き換えの受け取り.rs"]
mod 描画対象の書き換えの受け取り;
#[path = "renderer/描画束置き場def.rs"]
mod 描画束置き場def;
#[path = "renderer/描画段階資源def.rs"]
mod 描画段階資源def;
#[path = "renderer/描画発行内訳def.rs"]
mod 描画発行内訳def;
#[path = "renderer/提示資源.rs"]
mod 提示資源;
#[path = "renderer/照明問い合わせの書き込み内容.rs"]
mod 照明問い合わせの書き込み内容;
#[path = "renderer/空パスの定数の書き込み.rs"]
mod 空パスの定数の書き込み;
#[path = "renderer/読み戻し画像の読み出し元.rs"]
mod 読み戻し画像の読み出し元;
#[path = "renderer/読み戻す画像の種類def.rs"]
mod 読み戻す画像の種類def;

use crate::{vulkan, フレーム構成def::フレーム構成, 検証カウンタdef::検証カウンタ};

pub use generate::{レンダラーの作り方, レンダラーの生成条件, 空中遠近合成の有無};
pub use ウィンドウのハンドルの元def::ウィンドウのハンドルの元;
use シーンの描画寸法の中間画像def::シーンの描画寸法の中間画像;
pub use 描画の計測def::{CPU区間時間, 大気のベイク済み画像生成パス数の記録, 間接照明生成パス数の記録};
use 描画先構成def::描画先構成;
pub use 描画発行内訳def::{パス別描画発行, 描画発行内訳, 段別個体数, 点光源の影の記録内訳, 記録側の計数};

/// Vulkanインスタンス・デバイス・スワップチェーン・同期プリミティブを保持し、フレーム構成の順に描いて提示するレンダラー。
/// レンダラーは`レンダラーの作り方`に渡されたウィンドウのハンドルの元を`メインのウインドウの描画先`の描画面の中に所有し、サーフェスを破棄した後に手放す。そのため呼び出し元はウィンドウの寿命を保証しなくてよい。
///
/// `装置`はローダー・インスタンス・物理/論理デバイス・キューを持ち、破棄順序の制約を共有するため1つの型に閉じてある。
/// `メインのウインドウの描画先`は、メインのウインドウの描画面・スワップチェーンと提示同期・取得セマフォ・UIの頂点を持つ。
/// 提示セマフォの本数がスワップチェーンの決めた値と一致すること、ゼロ寸法や陳腐化のまま描画へ進めないこと、揃わない描画が決まった回数だけ続いたらエラーで返すことは、その中の`提示`が保つ。
/// `シーンの描画寸法の中間画像`は深度とポスト処理・局所可視性・時間再構成の3つの一式を持ち、4つをシーンの描画寸法が変わったときに揃って作り直す。
/// `描画束置き場`は読み込んだ描画束と、束へ付けた材質・スキン・布と、scene系パイプライン族が守るセットレイアウト(set0とset3を含む)を持ち、束の出し入れを全部が通ったときだけ確定する。
/// `照明問い合わせ資源`は進行中フレームスロットごとにヘッダ・方向光レコード列・局所光レコード列とディスクリプタセットを1組ずつ持ち、
/// フェンス通過後のスロットだけを書き換える(参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「段階導入」の段5)。
/// `フレーム進行`はコマンドバッファと描画完了フェンスを持ち、2つを同じスロットで参照する一致をこの型が保つ。
/// `描画段階資源`は、段階の追加でレンダラー直下のフィールドを増やさないための器である。
/// `パイプライン台帳`が対象にする族はシーンとシャドウであり、パイプラインキーから実体を引く唯一の経路として族ごとのパイプラインレイアウトも持つ
/// (参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「段階導入」の段6)。
/// `粒子`の有無がコンピュート更新と粒子描画パスの追加を決める。
/// `ui一式`の表示のオン/オフは入力側の有無で決まるため、常に生成する。
/// `計測`は描画の結果を変えずに描画の様子を外から観測させる計測と計器を持つ。
pub struct レンダラー {
    装置: vulkan::gpuの装置::GPUの装置,                                    // 生成後に変わらないVulkanハンドルの束
    メインのウインドウの描画先: ウインドウの描画先def::ウインドウの描画先, // メインのウインドウへ絵を出すための、そのウインドウだけの資源
    影の資源: vulkan::影の資源の組::影の資源の組,
    転送環境: vulkan::transfer::転送実行環境,
    描画束置き場: 描画束置き場def::描画束置き場, // 描画束と、束へ付けた材質・スキン・布と、セットレイアウト
    シェーダー定数: vulkan::uniform::フレームシェーダー定数,
    共有ディスクリプタ: vulkan::descriptor::共有ディスクリプタセット,
    照明問い合わせ資源: vulkan::照明問い合わせ資源::照明問い合わせ資源束, // 照明問い合わせのセット(set3)の資源の所有者
    フレーム進行: フレーム進行def::フレーム進行,                          // フレームスロットで参照する資源と巡回状態の束
    フレーム構成: フレーム構成,
    描画段階資源: 描画段階資源def::描画段階資源,                            // 空・大気・遠方環境・布シャドウなど7つの資源置き場(issue #189)
    パイプライン台帳: vulkan::パイプライン台帳::材質描画族パイプライン台帳, // 材質を読む描画族のパイプライン状態オブジェクトの台帳
    シーンの描画寸法の中間画像: シーンの描画寸法の中間画像,                 // シーンの描画寸法で確保する深度と3Dの中間画像の所有者
    粒子: Option<vulkan::particles::粒子リソース>,                          // `--particles`指定時のみ`Some`(判断29)
    計測: 描画の計測def::描画の計測,                                        // パス別GPU時間・CPU区間・実表示時刻の計測と、生成パス数と記録の計器
    ui一式: vulkan::ui::UIリソース,                                         // 開発用UI(egui)描画一式(判断33・34)
    読み戻しバッファ置き場: vulkan::readback::読み戻しバッファ置き場,       // 読み戻すフレームの転送元の寸法で確保する読み戻しバッファを0か1つ持つ
    検証カウンタ: 検証カウンタ,
}

impl Drop for レンダラー {
    fn drop(&mut self) {
        self.破棄する();
    }
}
