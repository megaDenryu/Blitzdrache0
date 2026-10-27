import type { 接続の状態, 購読の解除 } from '../../通信/index.ts'
import type { 道具のページの登録簿 } from '../登録簿/道具のページの登録簿.ts'
import type { 画面の内容 } from './画面の内容.ts'
import { 文書タブの集まり } from './文書タブの集まり.ts'
import type { 保存先の一覧の状態 } from './保存先の一覧の状態.ts'

// シェルのモデルとは、画面が映す状態(文書タブ・保存先の一覧・接続の状態・知らせ)を1か所で持ち、変わったら購読者へ知らせるもののことである。
// 通信と操作は、この値を書き換えるだけで、画面の部品を知らない。
export class シェルのモデル {
    readonly タブ: 文書タブの集まり
    private 保存先の一覧の今: 保存先の一覧の状態 = { 種類: '取得中' }
    private 接続の状態の今: 接続の状態 = '再接続している'
    private 知らせの今: string | null = null
    private readonly 購読者 = new Set<() => void>()

    constructor(readonly 登録簿: 道具のページの登録簿) {
        this.タブ = new 文書タブの集まり(() => this.変わったと知らせる())
    }

    購読する(受け手: () => void): 購読の解除 {
        this.購読者.add(受け手)
        return () => this.購読者.delete(受け手)
    }

    変わったと知らせる(): void {
        this.購読者.forEach((受け手) => 受け手())
    }

    接続の状態(): 接続の状態 {
        return this.接続の状態の今
    }

    接続の状態を置く(状態: 接続の状態): void {
        this.接続の状態の今 = 状態
        this.変わったと知らせる()
    }

    保存先の一覧を置く(一覧: 保存先の一覧の状態): void {
        this.保存先の一覧の今 = 一覧
        this.変わったと知らせる()
    }

    知らせる(文: string): void {
        this.知らせの今 = 文
        this.変わったと知らせる()
    }

    知らせを消す(): void {
        if (this.知らせの今 === null) return
        this.知らせの今 = null
        this.変わったと知らせる()
    }

    画面の内容(): 画面の内容 {
        const 選んでいる = this.タブ.選んでいるタブ()
        const 表示List = this.タブ.全部().map((タブ) => タブ.表示(タブ.番号 === 選んでいる?.番号))
        return {
            保存先の一覧: this.保存先の一覧の今,
            登録簿: this.登録簿,
            タブ: 表示List,
            選んでいるタブ: 選んでいる,
            選んでいるタブの表示: 表示List.find((表示) => 表示.選ばれているか) ?? null,
            接続の状態: this.接続の状態の今,
            知らせ: this.知らせの今,
        }
    }
}
