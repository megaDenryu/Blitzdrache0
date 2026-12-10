import type { 編集ファイルの窓口 } from '../道具のページの契約/index.ts'
import type { シェルのモデル } from '../モデル/シェルのモデル.ts'
import type { ファイルタブ } from '../モデル/ファイルタブ.ts'
import type { ファイルタブを開く係 } from '../サービス/ファイルタブを開く係.ts'
import type { ファイルタブを閉じる係 } from '../サービス/ファイルタブを閉じる係.ts'
import type { 編集の操作係 } from '../サービス/編集の操作係.ts'
import type { プロジェクトの中身の取得係 } from '../サービス/プロジェクトの中身の取得係.ts'

// シェルのサービスとは、シェルの画面の操作を結ぶ先の、モデルと操作の係をまとめたもののことである。画面の部品はこれを通してだけ、通信と状態に触れる。
export interface シェルのサービス {
    readonly モデル: シェルのモデル
    readonly 開く係: ファイルタブを開く係
    readonly 閉じる係: ファイルタブを閉じる係
    readonly 操作係: 編集の操作係
    readonly 中身係: プロジェクトの中身の取得係
    readonly 窓口を作る: (タブ: ファイルタブ) => 編集ファイルの窓口
}
