// 層と依存の向きを機械強制するための設定。
// 参照: `_doc/設計/エディターのWeb配信基盤の第2段の実装の設計.md`「持ち主と依存の向き」。
//
// 「知ってよい相手」の表をそのまま eslint-plugin-boundaries の規則へ写す。
// 道具のページは、生成した型とシェルの道具のページの契約だけを知る。通信の層を直接呼ばない。
import js from '@eslint/js'
import boundaries from 'eslint-plugin-boundaries'
import importPlugin from 'eslint-plugin-import'
import tseslint from 'typescript-eslint'

const 生成 = '生成'
const 通信 = '通信'
// 先に書いた要素が先に当たるため、契約を シェル より前に置く。
const 道具のページの契約 = '道具のページの契約'
const シェル = 'シェル'
// 道具のページの編集モデルは、画面と通信を知らない純粋な TypeScript であり、生成した型だけを知る。
const 編集モデル = '編集モデル'
const 道具のページ = '道具のページ'
const コンポジションルート = 'main'
// SengenUI は Git サブモジュールであり、本リポジトリの層の対象外(検査はしない)。
// ただし参照される側の要素としては宣言し、boundaries/include にも入れる。include の外のファイルは
// 依存の相手として見られず、SengenUI を知ってよい層の規則が効かなくなるためである。知ってよい層だけが参照する。
const SengenUI = 'SengenUI'

export default tseslint.config(
    {
        ignores: ['dist/**', 'src/生成/**', 'submodules/**', 'node_modules/**', 'eslint.config.js'],
    },
    js.configs.recommended,
    ...tseslint.configs.recommended,
    {
        files: ['src/**/*.ts'],
        plugins: {
            boundaries,
            import: importPlugin,
        },
        settings: {
            'import/resolver': {
                typescript: {
                    project: ['./tsconfig.json'],
                },
            },
            'boundaries/include': ['src/**/*.ts', 'submodules/SengenUI/**/*.ts'],
            'boundaries/elements': [
                { type: 生成, mode: 'full', pattern: ['src/生成/**'] },
                { type: 通信, mode: 'full', pattern: ['src/通信/**'] },
                { type: 道具のページの契約, mode: 'full', pattern: ['src/シェル/道具のページの契約/**'] },
                { type: シェル, mode: 'full', pattern: ['src/シェル/**'] },
                { type: 編集モデル, mode: 'full', pattern: ['src/道具のページ/*/編集モデル/**'] },
                { type: 道具のページ, mode: 'full', pattern: ['src/道具のページ/**'] },
                { type: コンポジションルート, mode: 'full', pattern: ['src/main.ts'] },
                { type: SengenUI, mode: 'full', pattern: ['submodules/SengenUI/**'] },
            ],
        },
        rules: {
            'boundaries/no-unknown': 'error',
            'boundaries/no-unknown-files': 'error',
            'boundaries/element-types': [
                'error',
                {
                    default: 'disallow',
                    rules: [
                        { from: [生成], allow: [生成] },
                        { from: [通信], allow: [通信, 生成] },
                        { from: [道具のページの契約], allow: [道具のページの契約, 生成, SengenUI] },
                        { from: [シェル], allow: [シェル, 道具のページの契約, 通信, 生成, SengenUI] },
                        { from: [編集モデル], allow: [編集モデル, 生成] },
                        { from: [道具のページ], allow: [道具のページ, 編集モデル, 道具のページの契約, 生成, SengenUI] },
                        {
                            from: [コンポジションルート],
                            allow: [コンポジションルート, シェル, 道具のページの契約, 道具のページ, 編集モデル, 通信, 生成, SengenUI],
                        },
                    ],
                },
            ],
            'import/no-cycle': ['error', { maxDepth: Infinity }],
        },
    },
)
