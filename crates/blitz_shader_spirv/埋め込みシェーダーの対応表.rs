// @explain @see @contract 埋め込むシェーダー1本ごとに、公開する静的値の名前と型・Slangのソース・エントリ関数・出力ファイル名を書く唯一の表。
// この表は`埋め込みシェーダーの対応表を展開する!`の呼び出しであり、同じ名前のマクロをライブラリとビルドスクリプトがそれぞれ定義してこのファイルを取り込む。
// 参照: 公開モジュールと静的値への展開は`crates/blitz_shader_spirv/src/lib.rs`、コンパイル対象の一覧への展開は`crates/blitz_shader_spirv/シェーダーのビルド/埋め込みシェーダーの対応表の展開.rs`。
// 注意: slangcへ渡すシェーダー段は静的値の型から導くため、シェーダー段を書く場所はこの表の型の欄の1か所だけである。
埋め込みシェーダーの対応表を展開する! {
    mod eguiの描画 {
        UI頂点SPIRV: 頂点段のSPIRV { ソース: "ui.slang", エントリ: "vertexMain", 出力: "ui_vertex.spv" },
        UI画素段SPIRV: 画素段のSPIRV { ソース: "ui.slang", エントリ: "fragmentMain", 出力: "ui_fragment.spv" },
    }
    /// @explain @purpose エディター用の重ね描きの層の線と三角形の頂点段と画素段のSPIR-V。ゲームの実行ファイルへ埋め込まないため、feature `重ね描き` を有効にしたときだけ公開する。
    #[cfg(feature = "重ね描き")]
    mod 重ね描き {
        重ね描きの頂点SPIRV: 頂点段のSPIRV { ソース: "overlay.slang", エントリ: "vertexMain", 出力: "overlay_vertex.spv" },
        重ね描きの画素段SPIRV: 画素段のSPIRV { ソース: "overlay.slang", エントリ: "fragmentMain", 出力: "overlay_fragment.spv" },
    }
    mod xpbdの並列方式の計測 {
        積分SPIRV: コンピュートシェーダーのSPIRV { ソース: "xpbd_step.slang", エントリ: "integrateMain", 出力: "xpbd_integrate.spv" },
        乗数零化SPIRV: コンピュートシェーダーのSPIRV { ソース: "xpbd_step.slang", エントリ: "lambdaClearMain", 出力: "xpbd_lambda_clear.spv" },
        原子加算の拘束SPIRV: コンピュートシェーダーのSPIRV { ソース: "xpbd_atomic.slang", エントリ: "constraintAtomicMain", 出力: "xpbd_atomic_constraint.spv" },
        原子加算の適用SPIRV: コンピュートシェーダーのSPIRV { ソース: "xpbd_atomic.slang", エントリ: "applyAtomicMain", 出力: "xpbd_atomic_apply.spv" },
        彩色の拘束SPIRV: コンピュートシェーダーのSPIRV { ソース: "xpbd_coloring.slang", エントリ: "constraintColoredMain", 出力: "xpbd_coloring_constraint.spv" },
        二段階の拘束SPIRV: コンピュートシェーダーのSPIRV { ソース: "xpbd_two_stage.slang", エントリ: "constraintCandidateMain", 出力: "xpbd_two_stage_constraint.spv" },
        二段階の集約SPIRV: コンピュートシェーダーのSPIRV { ソース: "xpbd_two_stage.slang", エントリ: "gatherMain", 出力: "xpbd_two_stage_gather.spv" },
    }
    mod クラスタ選別 {
        選別SPIRV: コンピュートシェーダーのSPIRV { ソース: "cluster_light_assignment.slang", エントリ: "computeMain", 出力: "cluster_light_assignment.spv" },
    }
    mod シーン描画 {
        /// @explain 4組の画素段が共有するシーンの頂点段。
        頂点SPIRV: 頂点段のSPIRV { ソース: "scene.slang", エントリ: "vertexMain", 出力: "vertex.spv" },
        /// @contract @explain 定数近似の契約の標準金属粗さ物理ベース材質の画素段。
        画素段SPIRV: 画素段のSPIRV { ソース: "scene.slang", エントリ: "fragmentMain", 出力: "fragment.spv" },
        /// @contract @explain 遠方環境の契約の標準金属粗さ物理ベース材質の画素段。
        遠方環境の画素段SPIRV: 画素段のSPIRV { ソース: "scene_distant_environment.slang", エントリ: "fragmentMain", 出力: "scene_distant_environment_fragment.spv" },
        /// @contract @explain 定数近似の契約の地表の層の重ね合わせの画素段。
        地表の層の画素段SPIRV: 画素段のSPIRV { ソース: "scene_surface_layer.slang", エントリ: "fragmentMain", 出力: "scene_surface_layer_fragment.spv" },
        /// @contract @explain 遠方環境の契約の地表の層の重ね合わせの画素段。
        地表の層の遠方環境の画素段SPIRV: 画素段のSPIRV { ソース: "scene_surface_layer_distant_environment.slang", エントリ: "fragmentMain", 出力: "scene_surface_layer_distant_environment_fragment.spv" },
    }
    mod シャドウ {
        シャドウ頂点SPIRV: 頂点段のSPIRV { ソース: "shadow.slang", エントリ: "vertexMain", 出力: "shadow_vertex.spv" },
        シャドウ画素段SPIRV: 画素段のSPIRV { ソース: "shadow.slang", エントリ: "fragmentMain", 出力: "shadow_fragment.spv" },
    }
    mod スキニング {
        スキニングSPIRV: コンピュートシェーダーのSPIRV { ソース: "skinning.slang", エントリ: "computeMain", 出力: "skinning_compute.spv" },
    }
    mod 遠方環境 {
        遠方環境SPIRV: コンピュートシェーダーのSPIRV { ソース: "distant_environment.slang", エントリ: "computeMain", 出力: "distant_environment.spv" },
    }
    mod 局所可視性 {
        遮蔽の標本化SPIRV: コンピュートシェーダーのSPIRV { ソース: "local_visibility_occlusion.slang", エントリ: "computeMain", 出力: "local_visibility_occlusion.spv" },
        両側ぼかしSPIRV: コンピュートシェーダーのSPIRV { ソース: "local_visibility_blur.slang", エントリ: "computeMain", 出力: "local_visibility_blur.spv" },
    }
    /// @explain @contract 空パスと空中遠近合成のSPIR-V。頂点段は2つの画素段が共有する。
    mod 空 {
        /// @explain 空パスと空中遠近合成が共有する頂点段。
        空頂点SPIRV: 頂点段のSPIRV { ソース: "sky_frame.slang", エントリ: "vertexMain", 出力: "sky_vertex.spv" },
        空画素段SPIRV: 画素段のSPIRV { ソース: "sky_atmosphere.slang", エントリ: "fragmentMain", 出力: "sky_atmosphere_fragment.spv" },
        空中遠近合成画素段SPIRV: 画素段のSPIRV { ソース: "aerial_composite.slang", エントリ: "fragmentMain", 出力: "aerial_composite_fragment.spv" },
    }
    mod 光のにじみ {
        /// @explain 縮小側の前処理と縮小が共有する頂点段。
        光のにじみ縮小側頂点SPIRV: 頂点段のSPIRV { ソース: "bloom_down.slang", エントリ: "vertexMain", 出力: "bloom_down_vertex.spv" },
        光のにじみ前処理SPIRV: 画素段のSPIRV { ソース: "bloom_down.slang", エントリ: "prefilterMain", 出力: "bloom_prefilter.spv" },
        光のにじみ縮小SPIRV: 画素段のSPIRV { ソース: "bloom_down.slang", エントリ: "downsampleMain", 出力: "bloom_downsample.spv" },
        光のにじみ拡大側頂点SPIRV: 頂点段のSPIRV { ソース: "bloom_up.slang", エントリ: "vertexMain", 出力: "bloom_up_vertex.spv" },
        光のにじみ拡大SPIRV: 画素段のSPIRV { ソース: "bloom_up.slang", エントリ: "upsampleMain", 出力: "bloom_upsample.spv" },
    }
    /// @explain @contract 時間再構成の頂点段と、履歴の組の種類ごとの2本の画素段のSPIR-V。頂点段は2本の画素段が共有する。
    mod 時間再構成 {
        頂点SPIRV: 頂点段のSPIRV { ソース: "temporal_reconstruction_frame.slang", エントリ: "vertexMain", 出力: "temporal_reconstruction_vertex.spv" },
        覆いの割合つきの画素段SPIRV: 画素段のSPIRV { ソース: "temporal_reconstruction.slang", エントリ: "fragmentMain", 出力: "temporal_reconstruction_fragment.spv" },
        色と奥行きだけの画素段SPIRV: 画素段のSPIRV { ソース: "temporal_reconstruction_color_and_depth.slang", エントリ: "fragmentMain", 出力: "temporal_reconstruction_color_and_depth_fragment.spv" },
    }
    mod 自動露出 {
        集計SPIRV: コンピュートシェーダーのSPIRV { ソース: "auto_exposure_histogram.slang", エントリ: "computeMain", 出力: "auto_exposure_histogram.spv" },
        導出と適応SPIRV: コンピュートシェーダーのSPIRV { ソース: "auto_exposure_resolve.slang", エントリ: "computeMain", 出力: "auto_exposure_resolve.spv" },
    }
    mod 大気のベイク済み画像 {
        大気透過率SPIRV: コンピュートシェーダーのSPIRV { ソース: "atmosphere_transmittance.slang", エントリ: "computeMain", 出力: "atmosphere_transmittance.spv" },
        大気多重散乱SPIRV: コンピュートシェーダーのSPIRV { ソース: "atmosphere_multiscatter.slang", エントリ: "computeMain", 出力: "atmosphere_multiscatter.spv" },
        大気スカイビューSPIRV: コンピュートシェーダーのSPIRV { ソース: "atmosphere_skyview.slang", エントリ: "computeMain", 出力: "atmosphere_skyview.spv" },
        大気空中遠近SPIRV: コンピュートシェーダーのSPIRV { ソース: "atmosphere_aerial.slang", エントリ: "computeMain", 出力: "atmosphere_aerial.spv" },
    }
    mod 点光源の影 {
        点光源の影の頂点SPIRV: 頂点段のSPIRV { ソース: "point_light_shadow.slang", エントリ: "vertexMain", 出力: "point_light_shadow_vertex.spv" },
        点光源の影の画素段SPIRV: 画素段のSPIRV { ソース: "point_light_shadow.slang", エントリ: "fragmentMain", 出力: "point_light_shadow_fragment.spv" },
    }
    mod 派生表現 {
        拡散照度SPIRV: コンピュートシェーダーのSPIRV { ソース: "diffuse_irradiance.slang", エントリ: "computeMain", 出力: "diffuse_irradiance.spv" },
        鏡面畳込みSPIRV: コンピュートシェーダーのSPIRV { ソース: "specular_prefilter.slang", エントリ: "computeMain", 出力: "specular_prefilter.spv" },
        反射率積分表SPIRV: コンピュートシェーダーのSPIRV { ソース: "brdf_integration.slang", エントリ: "computeMain", 出力: "brdf_integration.spv" },
    }
    /// @explain @see 布シミュレーションのコンピュートと、布の描画とシャドウのSPIR-V(判断54)。
    mod 布 {
        介入SPIRV: コンピュートシェーダーのSPIRV { ソース: "cloth_step.slang", エントリ: "interventionMain", 出力: "cloth_intervention.spv" },
        積分SPIRV: コンピュートシェーダーのSPIRV { ソース: "cloth_step.slang", エントリ: "integrateMain", 出力: "cloth_integrate.spv" },
        目標の確定SPIRV: コンピュートシェーダーのSPIRV { ソース: "cloth_target.slang", エントリ: "targetUpdateMain", 出力: "cloth_target_update.spv" },
        乗数零化SPIRV: コンピュートシェーダーのSPIRV { ソース: "cloth_constraint.slang", エントリ: "lambdaClearMain", 出力: "cloth_lambda_clear.spv" },
        拘束SPIRV: コンピュートシェーダーのSPIRV { ソース: "cloth_constraint.slang", エントリ: "constraintMain", 出力: "cloth_constraint.spv" },
        目標拘束SPIRV: コンピュートシェーダーのSPIRV { ソース: "cloth_target.slang", エントリ: "targetConstraintMain", 出力: "cloth_target_constraint.spv" },
        曲げ拘束SPIRV: コンピュートシェーダーのSPIRV { ソース: "cloth_bending.slang", エントリ: "bendingConstraintMain", 出力: "cloth_bending_constraint.spv" },
        ハッシュ消去SPIRV: コンピュートシェーダーのSPIRV { ソース: "cloth_hash.slang", エントリ: "hashClearMain", 出力: "cloth_hash_clear.spv" },
        ハッシュ格納SPIRV: コンピュートシェーダーのSPIRV { ソース: "cloth_hash.slang", エントリ: "hashStoreMain", 出力: "cloth_hash_store.spv" },
        分離SPIRV: コンピュートシェーダーのSPIRV { ソース: "cloth_separate.slang", エントリ: "separateMain", 出力: "cloth_separate.spv" },
        床とカプセルの押し出しSPIRV: コンピュートシェーダーのSPIRV { ソース: "cloth_finish.slang", エントリ: "collisionPushOutMain", 出力: "cloth_collision_push_out.spv" },
        仕上げSPIRV: コンピュートシェーダーのSPIRV { ソース: "cloth_finish.slang", エントリ: "finishMain", 出力: "cloth_finish.spv" },
        頂点生成SPIRV: コンピュートシェーダーのSPIRV { ソース: "cloth_vertex.slang", エントリ: "vertexGenMain", 出力: "cloth_vertex_gen.spv" },
        描画頂点SPIRV: 頂点段のSPIRV { ソース: "cloth_draw.slang", エントリ: "vertexMain", 出力: "cloth_draw_vertex.spv" },
        /// @contract @explain 定数近似の契約の布の描画の画素段。
        描画画素段SPIRV: 画素段のSPIRV { ソース: "cloth_draw.slang", エントリ: "fragmentMain", 出力: "cloth_draw_fragment.spv" },
        /// @contract @explain 遠方環境の契約の画素段。頂点段は定数近似の契約と同じものを組み合わせる。
        遠方環境の描画画素段SPIRV: 画素段のSPIRV { ソース: "cloth_draw_distant_environment.slang", エントリ: "fragmentMain", 出力: "cloth_draw_distant_environment_fragment.spv" },
        シャドウ頂点SPIRV: 頂点段のSPIRV { ソース: "cloth_shadow.slang", エントリ: "vertexMain", 出力: "cloth_shadow_vertex.spv" },
        シャドウ画素段SPIRV: 画素段のSPIRV { ソース: "cloth_shadow.slang", エントリ: "fragmentMain", 出力: "cloth_shadow_fragment.spv" },
    }
    mod 明るさの圧縮 {
        明るさの圧縮頂点SPIRV: 頂点段のSPIRV { ソース: "tonemap.slang", エントリ: "vertexMain", 出力: "tonemap_vertex.spv" },
        明るさの圧縮画素段SPIRV: 画素段のSPIRV { ソース: "tonemap.slang", エントリ: "fragmentMain", 出力: "tonemap_fragment.spv" },
    }
    /// @explain @contract 簡単な描き方の陰影の画素段と、仕上げと背景の色の頂点段と画素段のSPIR-V。陰影の頂点段はシーン描画と布の描画の頂点段をそのまま組む。
    mod 簡単な描き方 {
        /// @explain @contract シーン描画の頂点段と組む、簡単な陰影の画素段。
        シーンの簡単な陰影の画素段SPIRV: 画素段のSPIRV { ソース: "simple_scene.slang", エントリ: "fragmentMain", 出力: "simple_scene_fragment.spv" },
        /// @explain 布の描画の頂点段と組む、簡単な陰影の画素段。
        布の簡単な陰影の画素段SPIRV: 画素段のSPIRV { ソース: "simple_cloth.slang", エントリ: "fragmentMain", 出力: "simple_cloth_fragment.spv" },
        仕上げの頂点SPIRV: 頂点段のSPIRV { ソース: "simple_finish.slang", エントリ: "vertexMain", 出力: "simple_finish_vertex.spv" },
        仕上げの画素段SPIRV: 画素段のSPIRV { ソース: "simple_finish.slang", エントリ: "fragmentMain", 出力: "simple_finish_fragment.spv" },
        背景の色の頂点SPIRV: 頂点段のSPIRV { ソース: "simple_background.slang", エントリ: "vertexMain", 出力: "simple_background_vertex.spv" },
        背景の色の画素段SPIRV: 画素段のSPIRV { ソース: "simple_background.slang", エントリ: "fragmentMain", 出力: "simple_background_fragment.spv" },
    }
    mod 粒子 {
        粒子コンピュートSPIRV: コンピュートシェーダーのSPIRV { ソース: "particle.slang", エントリ: "computeMain", 出力: "particle_compute.spv" },
        粒子頂点SPIRV: 頂点段のSPIRV { ソース: "particle.slang", エントリ: "vertexMain", 出力: "particle_vertex.spv" },
        粒子画素段SPIRV: 画素段のSPIRV { ソース: "particle.slang", エントリ: "fragmentMain", 出力: "particle_fragment.spv" },
    }
}
