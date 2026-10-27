import { div, LV2HtmlComponentBase, textInput, 配線ポート, type DivC, type I配線可能 } from 'sengen-ui'
import { 入力欄のクラス, 押せるボタン } from '../../シェル/道具のページの契約/index.ts'
import { ボタンの並びのクラス, 数の操作部品のクラス } from './style.css.ts'
import type { 確認用の数の並びのページの状態 } from './確認用の数の並びのページの状態.ts'

export interface I数の操作部品配線 {
    on末尾へ足す(値: number): void
    on書き換える(位置: number, 値: number): void
}

// 数の操作部品とは、整数を入力し、末尾へ足すか、選んでいる位置を書き換えるかを選ぶ入力とボタンのことである。
// 入力の途中の文はページの状態に置くため、配置が作り直されても残る。ボタンは、整数として読めるときだけ押せる。
export class 数の操作部品 extends LV2HtmlComponentBase implements I配線可能<I数の操作部品配線> {
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<I数の操作部品配線>('数の操作部品')
    private readonly _足すボタン = new 押せるボタン('末尾へ足す')
    private readonly _書き換えるボタン = new 押せるボタン('書き換える')

    constructor(private readonly 状態: 確認用の数の並びのページの状態) {
        super()
        this._componentRoot = (
            div({ class: 数の操作部品のクラス }).childs([
                textInput({ value: 状態.値の下書き(), placeholder: '整数', inputMode: 'numeric', class: 入力欄のクラス }).tap((入力) =>
                    入力.onInput(() => {
                        状態.値の下書きを置く(入力.getValue())
                        this.映す()
                    })),
                div({ class: ボタンの並びのクラス }).childs([
                    this._足すボタン.onClick(() => this.足す()),
                    this._書き換えるボタン.onClick(() => this.書き換える())])])
        )
        this.映す()
    }

    配線する(配線: I数の操作部品配線): this {
        this._配線.配線する(配線)
        return this
    }

    映す(): void {
        const 整数 = this.状態.入力された整数()
        this._足すボタン.使えるかを設定する(整数 !== null)
        this._書き換えるボタン.使えるかを設定する(整数 !== null && this.状態.選んでいる位置() !== null)
    }

    private 足す(): void {
        const 値 = this.状態.入力された整数()
        if (値 === null) return
        this._配線.先.on末尾へ足す(値)
    }

    private 書き換える(): void {
        const 値 = this.状態.入力された整数()
        const 位置 = this.状態.選んでいる位置()
        if (値 === null || 位置 === null) return
        this._配線.先.on書き換える(位置, 値)
    }
}
