import { DivC } from 'sengen-ui'
import type { 配置への載り方の素データKind } from '../../../生成/人物定義.ts'
import { 配置の印のクラス } from './style.css.ts'

const 印の文: Record<配置への載り方の素データKind, string | undefined> = {
    載っている: undefined,
    載っていない: '配置ファイル `人物/人物の配置.json` に載っていない(試遊に出ない。載せ方は説明書の5節)',
    配置ファイルを読めない: '配置ファイル `人物/人物の配置.json` を読めない(載っているかを確かめられない)',
}

// 配置への載り方の印とは、人物が配置ファイルに載っているかを、載っていないときと配置ファイルを読めないときだけ文で出す印のことである。
// 載っているかは、素データが持つ値をそのまま出す。ここでは調べない。
export class 配置への載り方の印 extends DivC {
    constructor() {
        super({ class: 配置の印のクラス })
        this.toggleAttribute('hidden', true, '')
    }

    映す(載り方: 配置への載り方の素データKind): void {
        const 文 = 印の文[載り方]
        this.toggleAttribute('hidden', 文 === undefined, '')
        this.setTextContent(文 ?? '')
    }
}
