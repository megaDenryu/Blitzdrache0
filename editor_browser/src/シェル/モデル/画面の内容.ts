import type { 接続の状態 } from '../../通信/index.ts'
import type { 道具のページの登録簿 } from '../登録簿/道具のページの登録簿.ts'
import type { 文書タブ } from './文書タブ.ts'
import type { 文書タブの表示 } from './文書タブの表示.ts'
import type { 保存先の一覧の状態 } from './保存先の一覧の状態.ts'

// 画面の内容とは、モデルが画面へ映すために、ある時点の状態を写して渡す変わらない値のことである。画面の部品はこの値だけを読み、モデルを書き換えない。
export interface 画面の内容 {
    readonly 保存先の一覧: 保存先の一覧の状態
    readonly 登録簿: 道具のページの登録簿
    readonly タブ: readonly 文書タブの表示[]
    readonly 選んでいるタブ: 文書タブ | null
    readonly 選んでいるタブの表示: 文書タブの表示 | null
    readonly 接続の状態: 接続の状態
    readonly 知らせ: readonly string[]
}
