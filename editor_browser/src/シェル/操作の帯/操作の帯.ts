import { div, LV2HtmlComponentBase, 配線ポート, type DivC, type I配線可能 } from 'sengen-ui'
import { 押せるボタン } from '../道具のページの契約/index.ts'
import { 操作の帯のクラス, 未保存の状態, 保存のボタンのクラス } from './style.css.ts'

export interface I操作の帯配線 {
    on取り消す(): void
    onやり直す(): void
    on保存する(): void
}

// 操作の帯とは、選んでいるファイルの取り消し・やり直し・保存の3つのボタンを並べた部品のことである。道具に依らない入口であるため、シェルが持つ。
// 広い画面ではファイルタブの帯の隣、狭い画面では上の帯に置く。
export class 操作の帯 extends LV2HtmlComponentBase implements I配線可能<I操作の帯配線> {
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<I操作の帯配線>('操作の帯')
    private readonly _取り消し = new 押せるボタン('取り消し')
    private readonly _やり直し = new 押せるボタン('やり直し')
    private readonly _保存 = new 押せるボタン('保存').addClass(保存のボタンのクラス)

    constructor() {
        super()
        this._componentRoot = (
            div({ class: 操作の帯のクラス }).childs([
                this._取り消し.onClick(() => this._配線.先.on取り消す()),
                this._やり直し.onClick(() => this._配線.先.onやり直す()),
                this._保存.onClick(() => this._配線.先.on保存する())])
        )
        this.映す(false, false)
    }

    配線する(配線: I操作の帯配線): this {
        this._配線.配線する(配線)
        return this
    }

    // 操作できるのは、ファイルを選んでいて、変更の通知がつながっているときである。未保存のときは保存ボタンを強調する。
    映す(操作できるか: boolean, 未保存か: boolean): void {
        this._取り消し.使えるかを設定する(操作できるか)
        this._やり直し.使えるかを設定する(操作できるか)
        this._保存.使えるかを設定する(操作できるか)
        this._保存.toggleAttribute(未保存の状態.attribute, 操作できるか && 未保存か, 未保存の状態.value.未保存)
    }
}
