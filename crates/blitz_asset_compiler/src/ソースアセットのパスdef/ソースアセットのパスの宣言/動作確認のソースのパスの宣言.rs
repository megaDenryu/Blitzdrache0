//! @explain @purpose 動作確認のソースのパスの宣言: 動作確認の検収が読む小さなシーンのglTFと、その共有バッファと画像。
//!
//! 共有バッファと画像も宣言するのは、glTFが `uri` で指すためglTFファイルだけがあっても読めず、揃っているかを見る側と複製する側がその名前を要るためである。

blitz_file::パスの木! {
    /// @purpose 動作確認の検収が読む小さなシーン。
    pub 動作確認のソースのパス {
        板: ファイル = "quad.gltf",
        /// @explain 色だけが違う代わりの板のglTFファイル。
        代替板: ファイル = "quad_alt.gltf",
        /// @explain 板の2つのglTFファイルが共有するバッファ。
        板の共有バッファ: ファイル = "quad.bin",
        板のベースカラー: ファイル = "quad_base_color.png",
        代替板のベースカラー: ファイル = "quad_alt_color.png",
        /// @explain 影の検収のシーンのglTFファイル。
        影のシーン: ファイル = "shadow_scene.gltf",
        /// @explain 影の検収のシーンの共有バッファ。
        影のシーンの共有バッファ: ファイル = "shadow_scene.bin",
        /// @explain 影の検収のシーンの白い画像。
        影のシーンの白: ファイル = "shadow_scene_white.png",
        /// @explain 同じ形を2材質で塗る材質境界の検収のglTFファイル。
        二材質: ファイル = "multi_material_two.gltf",
        /// @explain 色だけが違う代わりの二材質のglTFファイル。
        代替二材質: ファイル = "multi_material_two_alt.gltf",
        /// @explain 同じ形を1材質で塗る対照のglTFファイル。
        単一材質: ファイル = "multi_material_one.gltf",
        /// @explain 材質境界の検収のglTFファイルが共有するバッファ。
        材質境界の検収の共有バッファ: ファイル = "multi_material.bin",
        /// @explain 遠方環境の消費の検収のglTFファイル。
        遠方環境の検収: ファイル = "indirect_probe.gltf",
        遠方環境の検収の共有バッファ: ファイル = "indirect_probe.bin",
    }
}
