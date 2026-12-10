import { type 文字の欄の宛先, 位置で指す宛先か, 文を変えるコマンド, 文を判定する } from '../操作/index.ts'
import type { 下書き帳 } from './下書き帳.ts'
import type { 位置がずれた回数 } from './位置がずれた回数.ts'
import type { 送り先 } from './映した内容と窓口.ts'
import type { 送信結果の反映 } from './送信結果の反映.ts'

// 文字の欄の確定の送り手とは、送信の列から渡された文字の欄の確定1つについて、送る直前の下書きと最後に映した素データに照らして、コマンドにして送るか、送らずに食い違ったにするかを決めて行うもののことである。
// 位置で指す宛先の下書きは、打ち始めたときより位置がずれた回数が増えていれば、コピーと今の値が同じでも別の対象かもしれないため、送らずに食い違ったにする。
// 送った結果が適用したでなければ、文字の欄の下書きを未送信として残し、自動では送り直さない。
export class 文字の欄の確定の送り手 {
    constructor(
        private readonly 下書き帳: 下書き帳,
        private readonly ずれ: 位置がずれた回数,
        private readonly 反映: 送信結果の反映,
    ) {}

    async 送る(宛先: 文字の欄の宛先, 文: string, 先: 送り先): Promise<void> {
        const 下書き = this.下書き帳.探す(宛先)
        if (下書き === undefined) return
        if (位置で指す宛先か(宛先) && 下書き.打ち始めたときの位置がずれた回数 < this.ずれ.今()) {
            this.反映.食い違った(宛先)
            return
        }
        switch (文を判定する(宛先, 文, 下書き.コピー, 先.素データ)) {
            case '素データと同じ':
                this.反映.文が素データへ入った(宛先, 文)
                return
            case '食い違った':
                this.反映.食い違った(宛先)
                return
            case '送る':
                await this.変えるコマンドを送る(宛先, 文, 先)
        }
    }

    private async 変えるコマンドを送る(宛先: 文字の欄の宛先, 文: string, 先: 送り先): Promise<void> {
        const コマンド = 文を変えるコマンド(先.素データ, 宛先, 文)
        if (コマンド === undefined) {
            this.反映.食い違った(宛先)
            return
        }
        const 結果 = await 先.窓口.コマンドの列を送る([コマンド])
        if (結果.種類 === '適用した') {
            this.反映.文が素データへ入った(宛先, 文)
            return
        }
        this.反映.文が適用されなかった(宛先)
        this.ずれ.送信の結果を受けて増やす(結果)
    }
}
