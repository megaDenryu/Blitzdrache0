import { DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 文のラベル } from '../進行の表/文のラベル.ts'
import { 場面を複写して足すコマンド } from './場面を足すコマンド.ts'
import { 確認つきの場面を消すボタン } from './確認つきの場面を消すボタン.ts'
import { 選んでいる場面の説明のクラス, 操作帯のクラス } from './style.css.ts'

// 場面の操作帯とは、場面の一覧の、選んでいる場面を並べ替える・複写して足す・消すボタンを並べた帯のことである。
// 操作の対象は、押したときに選んでいる場面である。場面を選んでいないときは、どのボタンも押せない。
export class 場面の操作帯 extends DivC {
    private readonly 説明 = new 文のラベル({ class: 選んでいる場面の説明のクラス })
    private readonly 上へボタン: 押せるボタン
    private readonly 下へボタン: 押せるボタン
    private readonly 複写ボタン: 押せるボタン
    private readonly 消すボタン: 確認つきの場面を消すボタン
    private 選んでいた番号: number | undefined

    constructor(private readonly 状態: 人物定義のページの状態) {
        super({ class: 操作帯のクラス })
        this.上へボタン = new 押せるボタン('上へ').onClick(() => this.動かす(-1))
        this.下へボタン = new 押せるボタン('下へ').onClick(() => this.動かす(1))
        this.複写ボタン = new 押せるボタン('複写して足す').onClick(() => this.複写する())
        this.消すボタン = new 確認つきの場面を消すボタン(() => this.消す())
        this.childs([this.説明, this.上へボタン, this.下へボタン, this.複写ボタン, this.消すボタン])
    }

    映す(素データ: 人物定義の表示用の素データ): void {
        const 番号 = this.状態.選んでいる場面()?.番号
        if (番号 !== this.選んでいた番号) this.消すボタン.確認待ちを解く()
        this.選んでいた番号 = 番号
        this.説明.文を置く(番号 === undefined ? '場面を選ぶと、並べ替え・複写・削除ができる' : `選んでいる場面: 場面${番号 + 1}(複写は直後へ足す)`)
        this.上へボタン.使えるかを設定する(番号 !== undefined && 番号 > 0)
        this.下へボタン.使えるかを設定する(番号 !== undefined && 番号 < 素データ.場面list.length - 1)
        this.複写ボタン.使えるかを設定する(番号 !== undefined)
        this.消すボタン.使えるかを設定する(番号 !== undefined)
    }

    private 動かす(向き: number): void {
        const 番号 = this.状態.選んでいる場面()?.番号
        if (番号 !== undefined) this.状態.操作を渡す({ 領域: '場面', 種類: '場面を動かす', 番号, 先の番号: 番号 + 向き })
    }

    private 複写する(): void {
        const 選択 = this.状態.選んでいる場面()
        if (選択 !== undefined) this.状態.操作を渡す(場面を複写して足すコマンド(選択.場面, 選択.番号))
    }

    private 消す(): void {
        const 番号 = this.状態.選んでいる場面()?.番号
        if (番号 !== undefined) this.状態.操作を渡す({ 領域: '場面', 種類: '場面を消す', 番号 })
    }
}
