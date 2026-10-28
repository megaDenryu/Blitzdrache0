import { シートを更新する, type 仕様文書 } from '../仕様文書.ts'
import type { I文書コマンド } from './文書コマンド.ts'

export class 値オブジェクトを削除するコマンド implements I文書コマンド {
    constructor(
        readonly シート識別子: string,
        readonly 位置: number,
    ) {}

    適用する(文書: 仕様文書): 仕様文書 {
        return シートを更新する(文書, this.シート識別子, シート => シート.値オブジェクトを削除する(this.位置))
    }
}
