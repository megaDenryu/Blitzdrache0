import { シートを更新する, type 仕様文書 } from '../仕様文書.ts'
import type { I文書コマンド } from './文書コマンド.ts'

export class 共用体名を変更するコマンド implements I文書コマンド {
    constructor(
        readonly シート識別子: string,
        readonly 新共用体名: string,
    ) {}

    適用する(文書: 仕様文書): 仕様文書 {
        return シートを更新する(文書, this.シート識別子, シート => シート.共用体名を変更する(this.新共用体名))
    }
}
