//! 開発ツールの唯一の入口。`cargo xtask <コマンド>` で呼ぶ。参照: CLAUDE.md「ツールとドキュメントの配置」
//!
//! このファイルはコードの行が100行を超える。Rustがクレートの根の `mod` の宣言を1つのファイルへ集めることを要求するため、
//! コマンドを1つ足すたびに下の並びが1行ずつ伸びるからである。並びは1つのデータを成す宣言であり、行数で切ると
//! どのコマンドが在るかを1画面で読めるという一覧性そのものが壊れるため分割しない。
//! 参照: `xtask/src/conform/行数の超過を許す台帳.rs`(超過を許す台帳)、CLAUDE.md「100行超過の再設計と台帳の現状」。
mod acceptance;
mod bench;
mod conform;
mod depth_prepass_cost;
mod dispatch;
mod editor;
#[path = "glbの確認.rs"]
mod glbの確認;
#[path = "graphiteの生成物の照合.rs"]
mod graphiteの生成物の照合;
#[path = "hdr輝度.rs"]
mod hdr輝度;
mod ibl_step;
#[path = "lodのひび割れ.rs"]
mod lodのひび割れ;
mod m10_bench;
mod m11_soak;
mod ow3_dod;
mod ow4_bench;
mod smoke;
mod verify;
#[path = "xpbdソルバーの計測.rs"]
mod xpbdソルバーの計測;
#[path = "アセットのコンパイル.rs"]
mod アセットのコンパイル;
#[path = "アセットの取得.rs"]
mod アセットの取得;
#[path = "アセットの監視.rs"]
mod アセットの監視;
#[path = "アセット生成器.rs"]
mod アセット生成器;
#[path = "インストーラーの組み立て.rs"]
mod インストーラーの組み立て;
#[path = "エディターのシーンビュー4つのgpu時間の計測.rs"]
mod エディターのシーンビュー4つのgpu時間の計測;
#[path = "エディターの地形の焼き直しの計測.rs"]
mod エディターの地形の焼き直しの計測;
#[path = "エディターの画面の自動テスト.rs"]
mod エディターの画面の自動テスト;
#[path = "ゲームのパスの並びの照合.rs"]
mod ゲームのパスの並びの照合;
#[path = "ゲームのマップの生成.rs"]
mod ゲームのマップの生成;
#[path = "コマンドui.rs"]
mod コマンドui;
#[path = "シェーダーの再読み込みの描画.rs"]
mod シェーダーの再読み込みの描画;
#[path = "シェーダーの複写.rs"]
mod シェーダーの複写;
#[path = "ストリーミングの報告.rs"]
mod ストリーミングの報告;
#[path = "ストリーミングの計測.rs"]
mod ストリーミングの計測;
#[path = "ソースアセットの生成.rs"]
mod ソースアセットの生成;
#[path = "テクスチャの圧縮.rs"]
mod テクスチャの圧縮;
#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;
#[path = "ファイルごとの内容ハッシュの表.rs"]
mod ファイルごとの内容ハッシュの表;
#[path = "ファイルの走査.rs"]
mod ファイルの走査;
#[path = "メモリの標本抽出.rs"]
mod メモリの標本抽出;
#[path = "リポジトリのパス.rs"]
mod リポジトリのパス;
#[path = "リリースビルド.rs"]
mod リリースビルド;
#[path = "一日の代表時刻.rs"]
mod 一日の代表時刻;
#[path = "世界の準備.rs"]
mod 世界の準備;
#[path = "個体のlod.rs"]
mod 個体のlod;
#[path = "個体のストリーミング.rs"]
mod 個体のストリーミング;
#[path = "個体の描画.rs"]
mod 個体の描画;
#[path = "個体の間引き.rs"]
mod 個体の間引き;
#[path = "動きベクトル.rs"]
mod 動きベクトル;
#[path = "原点移動の不変性.rs"]
mod 原点移動の不変性;
#[path = "型の分量.rs"]
mod 型の分量;
#[path = "報告の行の鍵def.rs"]
mod 報告の行の鍵def;
#[path = "報告の見出しdef.rs"]
mod 報告の見出しdef;
#[path = "報告の解析.rs"]
mod 報告の解析;
#[path = "場所巡りのゲーム.rs"]
mod 場所巡りのゲーム;
#[path = "場所巡りのマップの種.rs"]
mod 場所巡りのマップの種;
#[path = "場所巡りの起動.rs"]
mod 場所巡りの起動;
#[path = "場所巡りを遊ぶ.rs"]
mod 場所巡りを遊ぶ;
#[path = "多光源の世界.rs"]
mod 多光源の世界;
#[path = "多光源クラスタ.rs"]
mod 多光源クラスタ;
#[path = "大気のベイク済み画像.rs"]
mod 大気のベイク済み画像;
#[path = "大気の参照の生成.rs"]
mod 大気の参照の生成;
#[path = "大規模世界のアセット.rs"]
mod 大規模世界のアセット;
#[path = "大規模世界の計測.rs"]
mod 大規模世界の計測;
#[path = "天空状態.rs"]
mod 天空状態;
#[path = "契約の書き出し.rs"]
mod 契約の書き出し;
#[path = "小物の描画.rs"]
mod 小物の描画;
#[path = "局所可視度.rs"]
mod 局所可視度;
#[path = "布のxpbd参照.rs"]
mod 布のxpbd参照;
#[path = "布の夜.rs"]
mod 布の夜;
#[path = "布の影の順序.rs"]
mod 布の影の順序;
#[path = "建物を焼く.rs"]
mod 建物を焼く;
#[path = "影の探針.rs"]
mod 影の探針;
#[path = "影の欠落.rs"]
mod 影の欠落;
#[path = "影の診断画像.rs"]
mod 影の診断画像;
#[path = "描画の出力の照合.rs"]
mod 描画の出力の照合;
#[path = "描画対象が無いときの布.rs"]
mod 描画対象が無いときの布;
#[path = "描画対象数の計測.rs"]
mod 描画対象数の計測;
#[path = "時刻別の空.rs"]
mod 時刻別の空;
#[path = "時間再構成.rs"]
mod 時間再構成;
#[path = "時間再構成の目視.rs"]
mod 時間再構成の目視;
#[path = "材質の確認.rs"]
mod 材質の確認;
#[path = "板の領域.rs"]
mod 板の領域;
#[path = "植生の実行.rs"]
mod 植生の実行;
#[path = "検証層の件数.rs"]
mod 検証層の件数;
#[path = "派生した環境.rs"]
mod 派生した環境;
#[path = "点光源の影.rs"]
mod 点光源の影;
#[path = "焼いた実行時形式の照合.rs"]
mod 焼いた実行時形式の照合;
#[path = "生のpng.rs"]
mod 生のpng;
#[path = "画素の領域.rs"]
mod 画素の領域;
#[path = "目視見本の世界の目視確認.rs"]
mod 目視見本の世界の目視確認;
#[path = "目視見本の世界の起動材料.rs"]
mod 目視見本の世界の起動材料;
#[path = "相対輝度.rs"]
mod 相対輝度;
#[path = "破綻防止帯.rs"]
mod 破綻防止帯;
#[path = "空のベイク済み画像.rs"]
mod 空のベイク済み画像;
#[path = "空の描画.rs"]
mod 空の描画;
#[path = "自動露出.rs"]
mod 自動露出;
#[path = "見本の世界の領域.rs"]
mod 見本の世界の領域;
#[path = "見本集落の描画.rs"]
mod 見本集落の描画;
#[path = "計数の整合.rs"]
mod 計数の整合;
#[path = "設計の検証.rs"]
mod 設計の検証;
#[path = "設計関係のモデル.rs"]
mod 設計関係のモデル;
#[cfg(test)]
#[path = "試験の一時ディレクトリdef.rs"]
mod 試験の一時ディレクトリdef;
#[path = "距離区分の影の継ぎ目.rs"]
mod 距離区分の影の継ぎ目;
#[path = "逆向き深度.rs"]
mod 逆向き深度;
#[path = "遠方環境.rs"]
mod 遠方環境;
#[path = "遠景.rs"]
mod 遠景;
#[path = "部品の並びの描画.rs"]
mod 部品の並びの描画;
#[path = "部品の道具.rs"]
mod 部品の道具;
#[path = "間接照明の探針.rs"]
mod 間接照明の探針;
#[path = "間接照明の費用.rs"]
mod 間接照明の費用;
#[path = "頂点の診断.rs"]
mod 頂点の診断;
fn main() -> std::process::ExitCode {
    dispatch::コマンド行の引数を割り当てる()
}
