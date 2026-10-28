import type { 編集ファイルの窓口 } from '../道具のページの契約/index.ts'
import type { シェルのモデル } from '../モデル/シェルのモデル.ts'
import type { 文書タブ } from '../モデル/文書タブ.ts'
import type { 文書タブを開く係 } from '../サービス/文書タブを開く係.ts'
import type { 文書タブを閉じる係 } from '../サービス/文書タブを閉じる係.ts'
import type { 編集の操作係 } from '../サービス/編集の操作係.ts'
import type { 保存先の一覧の取得係 } from '../サービス/保存先の一覧の取得係.ts'

// シェルのサービスとは、シェルの画面の操作を結ぶ先の、モデルと操作の係の一式のことである。画面の部品はこれを通してだけ、通信と状態に触れる。
export interface シェルのサービス {
    readonly モデル: シェルのモデル
    readonly 開く係: 文書タブを開く係
    readonly 閉じる係: 文書タブを閉じる係
    readonly 操作係: 編集の操作係
    readonly 一覧係: 保存先の一覧の取得係
    readonly 窓口を作る: (タブ: 文書タブ) => 編集ファイルの窓口
}
