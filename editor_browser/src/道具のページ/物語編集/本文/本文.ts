import { div, DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 物語帳の表示用の素データ } from '../../../生成/物語編集.ts'
import type { 入力位置の移動先 } from '../操作/index.ts'
import type { 物語編集のページの状態 } from '../ページの状態/index.ts'
import { ブロックの並び } from './ブロックの並び.ts'
import { 宛先の無くなった下書きの通知欄 } from './宛先の無くなった下書きの通知欄.ts'
import { 本文の操作係 } from './本文の操作係.ts'
import { 案内のクラス, 章が無い属性, 本文区画のクラス, 末尾のツールバーのクラス } from './style.css.ts'

// 本文とは、選んでいる章のブロックを書く区画のことである。上に宛先の無くなった下書きの通知欄、下に末尾へ場面区切りを入れるボタンを置く。
// 章が0個のときは、ブロックの並びと末尾のボタンを隠し、章を足すよう案内を出す。章がブロックを持たないときも、末尾へ場面区切りを入れられる。
export class 本文 extends DivC {
    private readonly 下書き通知: 宛先の無くなった下書きの通知欄
    private readonly 並び: ブロックの並び

    constructor(private readonly 状態: 物語編集のページの状態) {
        super({ class: 本文区画のクラス })
        const 操作 = new 本文の操作係(状態)
        this.下書き通知 = new 宛先の無くなった下書きの通知欄(状態)
        this.並び = new ブロックの並び(状態, 操作)
        this.childs([
            this.下書き通知,
            div({ class: 案内のクラス, text: '章が無い。「章を足す」で作ると、書き始められる' }),
            this.並び,
            div({ class: 末尾のツールバーのクラス }).child(new 押せるボタン('末尾へ場面区切りを入れる').onClick(() => 操作.末尾へ場面区切りを入れる())),
        ])
    }

    映す(帳: 物語帳の表示用の素データ): void {
        const 章 = this.状態.選んでいる章()
        this.toggleAttribute(章が無い属性.attribute, 章 === undefined, 章が無い属性.value.無い)
        this.下書き通知.映す()
        if (章 !== undefined) this.並び.映す(章, 帳.登場人物list)
    }

    入力位置を移す(求め: 入力位置の移動先): void {
        this.並び.入力位置を移す(求め)
    }
}
