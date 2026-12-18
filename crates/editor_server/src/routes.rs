//! @explain ルーターの組み立て。経路とハンドラの対応付けをこの1箇所へ集約する。

#[path = "routes/building_grid_get.rs"]
mod building_grid_get;
#[path = "routes/building_grid_put.rs"]
mod building_grid_put;
#[path = "routes/building_list_get.rs"]
mod building_list_get;
#[path = "routes/building_outline_catalog_get.rs"]
mod building_outline_catalog_get;
#[path = "routes/chunk_heightmap_get.rs"]
mod chunk_heightmap_get;
#[path = "routes/chunk_heightmap_put.rs"]
mod chunk_heightmap_put;
#[path = "routes/chunk_splat_weights_get.rs"]
mod chunk_splat_weights_get;
#[path = "routes/chunk_splat_weights_put.rs"]
mod chunk_splat_weights_put;
#[path = "routes/chunk_structure_get.rs"]
mod chunk_structure_get;
#[path = "routes/chunk_structure_put.rs"]
mod chunk_structure_put;
#[path = "routes/health_get.rs"]
mod health_get;
#[path = "routes/material_board_get.rs"]
mod material_board_get;
#[path = "routes/material_board_put.rs"]
mod material_board_put;
#[path = "routes/music_get.rs"]
mod music_get;
#[path = "routes/music_list_get.rs"]
mod music_list_get;
#[path = "routes/music_put.rs"]
mod music_put;
#[path = "routes/project_info_get.rs"]
mod project_info_get;
#[path = "routes/source_asset_export_post.rs"]
mod source_asset_export_post;
#[path = "routes/world_heightmap_get.rs"]
mod world_heightmap_get;
#[path = "routes/world_heightmap_put.rs"]
mod world_heightmap_put;
#[path = "routes/world_structure_get.rs"]
mod world_structure_get;
#[path = "routes/world_structure_put.rs"]
mod world_structure_put;
#[path = "routes/世界の区画割りの参照.rs"]
mod 世界の区画割りの参照;
#[path = "routes/静的配信.rs"]
mod 静的配信;

use axum::{Router, routing::get, routing::post};

use crate::{サーバー状態def::サーバー状態, 経路正規化アプリdef::経路正規化アプリ};

impl 経路正規化アプリ {
    pub fn fromサーバー状態の経路一覧(状態: サーバー状態) -> Self {
        let 静的配信ディレクトリ = 状態.静的配信ディレクトリ().clone();
        let ルーター = Router::new()
            .route("/api/生存確認", get(health_get::生存確認を返す))
            .route("/api/建物外形カタログ", get(building_outline_catalog_get::建物外形カタログを返す))
            .route("/api/建物一覧", get(building_list_get::建物一覧を返す))
            .route("/api/建物/{建物定義ID}/格子", get(building_grid_get::建物の格子を返す).put(building_grid_put::建物の格子を保存する))
            .route("/api/楽曲一覧", get(music_list_get::楽曲一覧を返す))
            .route("/api/楽曲/{楽曲ID}", get(music_get::楽曲を返す).put(music_put::楽曲を保存する))
            .route("/api/プロジェクト情報", get(project_info_get::プロジェクト情報を返す))
            .route("/api/大域世界/構造", get(world_structure_get::大域世界構造を返す).put(world_structure_put::大域世界構造を保存する))
            .route("/api/大域世界/高さ格子", get(world_heightmap_get::大域世界高さ格子を返す).put(world_heightmap_put::大域世界高さ格子を保存する))
            .route("/api/マテリアル台帳", get(material_board_get::マテリアル台帳を返す).put(material_board_put::マテリアル台帳を保存する))
            .route("/api/チャンク/{x}/{z}/構造", get(chunk_structure_get::チャンク構造を返す).put(chunk_structure_put::チャンク構造を保存する))
            .route("/api/チャンク/{x}/{z}/高さ格子", get(chunk_heightmap_get::チャンクの高さ格子を返す).put(chunk_heightmap_put::チャンクの高さ格子を保存する))
            .route("/api/チャンク/{x}/{z}/材質重み", get(chunk_splat_weights_get::チャンク材質重みを返す).put(chunk_splat_weights_put::チャンク材質重みを保存する))
            .route("/api/書き出し/ソースアセット", post(source_asset_export_post::ソースアセットを書き出す));
        let ルーター = 静的配信::静的配信を組み込む(ルーター, &静的配信ディレクトリ).with_state(状態);
        Self::from内側のルーター(ルーター)
    }
}
