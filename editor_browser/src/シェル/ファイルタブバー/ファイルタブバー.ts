import { div, LV2HtmlComponentBase, 配線ポート, type DivC, type I配線可能 } from 'sengen-ui'
import type { ファイルタブの表示 } from '../モデル/ファイルタブの表示.ts'
import { タブの見出し } from './タブの見出し.ts'
import { 向きの状態, ファイルタブバーのクラス } from './style.css.ts'

export interface Iファイルタブバーの接続 {
    on選ぶ(番号: number): void
    on閉じる(番号: number): void
}

export type ファイルタブバーの向き = '横' | '縦'

// ファイルタブバーとは、開いているファイルタブの見出しを並べる部品のことである。広い画面では右の上に横へ並べ、狭い画面では引き出しの中に縦へ並べる。
export class ファイルタブバー extends LV2HtmlComponentBase implements I配線可能<Iファイルタブバーの接続> {
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<Iファイルタブバーの接続>('ファイルタブバー')
    private 前の署名 = ''

    constructor() {
        super()
        this._componentRoot = div({ class: ファイルタブバーのクラス })
        this.向きを置く('横')
    }

    配線する(配線: Iファイルタブバーの接続): this {
        this._配線.配線する(配線)
        return this
    }

    向きを置く(向き: ファイルタブバーの向き): void {
        this._componentRoot.setAttribute(向きの状態.attribute, 向きの状態.value[向き])
    }

    // 内容が前と同じなら作り直さない。押している途中の見出しを、無関係な通知で壊さないためである。
    映す(タブList: readonly ファイルタブの表示[]): void {
        const 署名 = JSON.stringify(タブList)
        if (署名 === this.前の署名) return
        this.前の署名 = 署名
        this._componentRoot.clearChildren().childs(
            タブList.map((表示) =>
                new タブの見出し(表示).配線する({
                    on選ぶ: () => this._配線.先.on選ぶ(表示.番号),
                    on閉じる: () => this._配線.先.on閉じる(表示.番号),
                })))
    }
}
