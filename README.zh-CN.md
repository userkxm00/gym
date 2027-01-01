<p align="center">
  <img src="apps/desktop/ui/logo.png" width="128" alt="GymFlow 标志">
</p>

<h1 align="center">GymFlow</h1>

<p align="center">
  <strong>免费开源的健身房管理软件——为全世界的健身房而生。</strong><br>
  Windows 桌面应用（100% 离线可用）· 会员网站 · 可选云同步<br>
  Français · English · العربية · Español
</p>

<p align="center">
  <a href="https://github.com/userkxm00/gym/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/userkxm00/gym/ci.yml?branch=main&label=CI" alt="CI 状态"></a>
  <a href="https://github.com/userkxm00/gym/releases"><img src="https://img.shields.io/github/v/release/userkxm00/gym?display_name=tag&sort=semver" alt="最新版本"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/userkxm00/gym" alt="许可证: MIT"></a>
  <a href="https://github.com/userkxm00/gym/releases"><img src="https://img.shields.io/github/downloads/userkxm00/gym/total" alt="下载量"></a>
  <img src="https://img.shields.io/badge/Rust-1.75%2B-dea584?logo=rust&logoColor=black" alt="Rust 1.75+">
  <img src="https://img.shields.io/badge/platform-Windows-0EA5E9" alt="平台: Windows">
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ar.md">العربية</a> · <strong>简体中文</strong> · <a href="README.fr.md">Français</a> · <a href="README.es.md">Español</a>
</p>

<p align="center">
  <img src="assets/readme-hero.png" alt="GymFlow —— 重新想象健身房管理" width="860">
</p>

---

## 📖 目录

- [为什么选择 GymFlow？](#-为什么选择-gymflow)
- [功能](#-功能)
- [技术栈](#-技术栈)
- [架构](#-架构)
- [快速开始](#-快速开始)
- [Supabase 设置（可选云同步）](#-supabase-设置可选云同步)
- [网站部署（Vercel）](#-网站部署vercel)
- [项目结构](#-项目结构)
- [国际化](#-国际化)
- [路线图](#-路线图)
- [贡献](#-贡献)
- [安全](#-安全)
- [许可证](#-许可证)

## 💡 为什么选择 GymFlow？

大多数健身房软件价格昂贵、闭源、按月付费，而且一旦断网就无法使用。**GymFlow 不一样：**

- **免费开源（MIT）**——使用它、研究它、修改它、发布它。永远免费。
- **离线优先**——桌面应用运行在本地 SQLite 数据库上。没网？没关系，健身房照常运营。
- **数据属于你自己**——可选同步到**你自己的** Supabase 项目，密钥由你掌控。无厂商锁定，无月租。
- **为真实世界而建**——多语言（FR/EN/AR/ES）、多门店连锁、现金优先收款、WhatsApp 提醒、条码签到。
- **现代又快速**——原生 Rust 桌面应用（不是 Electron）、Fluent 界面、命令面板、键盘优先、动态仪表盘。
- **会员喜爱的网站**——查会员卡、看课程、约体验课——用他们的语言，在他们的手机上。

## ✨ 功能

### 🖥️ 桌面应用（Windows）

| 领域 | 亮点 |
|---|---|
| **会员** | 会员卡与编号、照片、WhatsApp 到期提醒、冻结/解冻、可打印会员卡 |
| **订阅与套餐** | 按时长与次数的套餐、签到时强制剩余次数、自动续费追踪 |
| **付款与收据** | 记录付款（现金/刷卡/转账/其他）、唯一收据号、可打印收据 |
| **签到** | 扫卡/条码或输入编号/电话——即时验证，次数耗尽拦截 |
| **商店 / POS** | 商品与库存、一键销售、低库存提醒、销售历史 |
| **教练与课程** | 教练档案、带容量的每周课程表 |
| **公告** | 启用同步后发布到网站 |
| **报表** | 6 个月收入图表、热销商品与套餐、每位员工的销售额、每家门店收入 |
| **审计日志** | 每项敏感操作都记录（谁、何时、做了什么）并有查看页 |
| **预订收件箱** | 网站的体验课/课程预订在此汇集（同步后） |
| **导出** | 一键导出 CSV（会员、付款、销售、支出） |
| **安全备份** | 每日自动备份（保留最近 7 份）、手动备份/恢复带完整性校验、屏幕锁定（Ctrl+L） |
| **效率** | 命令面板（Ctrl+K）、快捷键（F1）、舒适/紧凑两种密度、数字滚动动画统计 |
| **多门店** | 连锁支持：门店表、主门店 + 每台电脑的当前门店、会员与付款按门店标记 |
| **角色权限** | 老板 / 经理 / 员工（员工可用 PIN 登录）、权限控制的操作 |
| **更新** | 启动时检查更新 + 从 GitHub Releases 一键下载安装 |
| **云同步（可选）** | 基于发件箱（outbox）的 Supabase 推拉同步、分页、容忍断网 |

### 🌐 会员网站（Next.js）

- **订阅查询**——会员用电话或会员卡号查看剩余天数（隐私安全的 RPC）
- **套餐、教练、课表、新闻**——在桌面端管理，同步到网站
- **实时剩余名额**——每节课、每个日期的剩余容量
- **预订表单**——免费体验课或课程预订；请求送达桌面端收件箱
- **照片画廊**、深色/浅色模式、8 种预设色 + 健身房主色
- **在线支付按钮**——健身房配置支付链接后显示（Stripe Payment Links 或任意服务商）
- **四种语言自动检测** + 真实语言子路径（`/fr` `/en` `/ar` `/es`），阿拉伯语自动 RTL
- **PWA 就绪**、SEO 完整（sitemap、robots、OpenGraph、JSON-LD、hreflang）
- **四种语言的隐私、条款与支持页面**
- 可免费部署在 Vercel——见 [DEPLOY.md](DEPLOY.md)

### ☁️ 云同步（可选，Supabase）

- 离线优先发件箱模式：每次变更先本地排队，联网后推送
- 分页拉取——大量付款/考勤历史也能完整同步
- 行级安全（RLS）：网站（anon 密钥）只读 + 仅可插入预订；桌面端（service_role）是唯一全权限写入者
- 崩溃报告（可选，默认关闭）进入专用表——匿名，不含会员数据

## 🧰 技术栈

| 层 | 技术 |
|---|---|
| 桌面应用 | **Rust** + **Slint 1.19**（Fluent 风格、软件渲染）、SQLite（rusqlite 内嵌） |
| 安全 | Argon2 密码/PIN 哈希、系统钥匙串存储同步凭据 |
| 网络 | reqwest（blocking、rustls）—— Supabase REST、GitHub Releases |
| 云端 | **Supabase**（PostgreSQL、PostgREST、Auth、Storage）+ RLS |
| 网站 | **Next.js 14**（App Router）+ TypeScript, Liquid Glass 设计 |
| 安装包 | NSIS（FR/EN/AR/ES）、GitHub Actions（带测试门禁的 Windows 发布） |

## 🏗️ 架构

```mermaid
flowchart LR
    subgraph PC["Gym PC — Windows"]
        APP["Desktop app<br/>Rust + Slint"]
        DB[("SQLite<br/>offline-first")]
        OB[("Sync outbox")]
        APP --> DB
        APP --> OB
    end
    subgraph CLOUD["Supabase (your project)"]
        PG[("PostgreSQL<br/>+ RLS policies")]
        ST[("Storage<br/>gym-media bucket")]
    end
    subgraph WEB["Member website — Vercel"]
        SITE["Next.js site<br/>4 languages"]
    end
    OB -->|"push / pull<br/>(service_role key)"| PG
    SITE -->|"anon key: read-only<br/>+ booking inserts"| PG
    APP -->|"photos & logos"| ST
    SITE -->|"media URLs"| ST
    MEMBERS["Members' phones"] --> SITE
```

**预订流程：**访客在网站预约体验课 → `trial_bookings` 新增一行（anon 插入）→ 下次桌面同步拉取 → 出现在**预订收件箱**（带角标）→ 员工一键用 WhatsApp 确认。

## 🚀 快速开始

### 给健身房老板（无需代码）

1. 从[最新版本](https://github.com/userkxm00/gym/releases/latest)下载 **`GymFlow-Setup.exe`** 并安装（或运行便携版 `GymFlow.exe`）。
   > 首次启动可能触发 Windows SmartScreen 警告（未签名版本）——点击*更多信息*→*仍要运行*。配置代码签名证书后将提供签名版本（CI 已就绪）。
2. 一次性创建**老板账户**（健身房名称、邮箱、密码）。
3. 添加套餐、教练、课程、商品和会员即可——全部离线可用。可选云同步在**设置 → Supabase**；完整指南见 [DEPLOY.md](DEPLOY.md)。

数据存放在 `%LOCALAPPDATA%\GymFlow\`（`gymflow.db`、每日 `backups\`、`photos\`、`exports\`、`crash.log`）。升级永不删除数据。

### 给开发者

前置：**Rust**（稳定版，经 [rustup](https://rustup.rs)）和 **Node.js 18+**。桌面应用面向 Windows，但可在任何系统构建。

```bash
# 桌面应用
cd apps/desktop
cargo run            # 调试运行
cargo test           # 单元测试（CI 门禁——必须通过）
cargo build --release

# 网站（无后端时以演示模式运行）
cd apps/web
npm install
npm run dev          # http://localhost:3000
npm run build
```

## ☁️ Supabase 设置（可选云同步）

1. 在 [supabase.com](https://supabase.com) 创建项目。
2. 在 **SQL Editor** 中粘贴 [`supabase/schema.sql`](supabase/schema.sql) 的完整内容并点击 **Run**（表、RLS 策略、RPC、存储桶、种子设置）。
3. 从 **Settings → API** 复制：
   - **项目 URL** → 桌面端设置 + 网站环境变量
   - **anon 密钥** → 仅网站（可公开，由 RLS 保护）
   - **service_role 密钥** → 仅桌面应用——**绝不**放网站上

然后在桌面应用：**设置 → Supabase** → 填写 URL、密钥和 Supabase Auth 邮箱/密码 → *测试连接* → *同步*。完整指南：[DEPLOY.md](DEPLOY.md)。

### 网站环境变量（Vercel）

| 变量 | 值 |
|---|---|
| `NEXT_PUBLIC_SUPABASE_URL` | 你的项目 URL |
| `NEXT_PUBLIC_SUPABASE_ANON_KEY` | **anon** 密钥 |
| `NEXT_PUBLIC_SITE_URL` | 你的公开网站 URL（SEO/OG） |

在 Vercel 导入仓库，**Root Directory = `apps/web`** 并部署。缺少这些变量时网站以演示模式运行。

## 🗂️ 项目结构

```
apps/desktop/          Rust + Slint Windows 应用
  src/main.rs          接线、处理器、更新、崩溃报告
  src/db.rs            SQLite 事实来源（+ 迁移、测试）
  src/sync.rs          Supabase 发件箱同步（推送/拉取、分页）
  src/i18n.rs          金额格式化 + tr() 字典（FR/EN/AR/ES）
  ui/app.slint         全部界面（13 页、命令面板、锁屏…）
  ui/icons/            35 个描边 SVG 图标
apps/web/              Next.js 会员网站
  app/                 路由 incl. /book, /privacy, /terms, /support
  components/          Header, Home, Plans, Schedule, BookingForm…
  lib/i18n.ts          四语言字典（FR/EN/AR/ES）
  middleware.ts        /fr /en /ar /es 语言子路径
supabase/schema.sql    冻结的数据库契约（在 SQL Editor 中应用一次）
packaging/             NSIS 安装包（FR/EN/AR/ES）+ 图标素材
.github/workflows/     CI（测试 + 网站构建）与带门禁的发布
DEPLOY.md              逐步部署指南
```

## 🌍 国际化

应用支持 **Français、English、العربية、Español**——字典设计让新增语言只改一个文件：

- **桌面端：**每条文案都经 `root.tr(lang, "English key")`。键集中在单个字典（`apps/desktop/src/i18n.rs` 的 `lookup()`）中，每种语言一列。Rust 侧消息用 `pick(lang, fr, en, ar, es)`。
- **网站：**`lib/i18n.ts` 中的类型化字典——任一语言缺键时 TypeScript 会拒绝构建。
- **文档：**本 README 有英文、阿拉伯语、简体中文、法语和西班牙语版本（见顶部切换）。

**想用你的语言运行 GymFlow？** 提交一个添加你语言列的 PR——我们乐意发布！🌍

## 🗺️ 路线图

- [x] 多语言应用（FR/EN/AR/ES）+ RTL 网站
- [x] 基于键的 i18n 字典（新语言 = 一列）
- [x] 应用内更新（下载 → 安装 → 重启）
- [x] 多门店连锁 + 按门店收入报表
- [x] 可选匿名崩溃报告
- [x] 套餐卡上的在线支付按钮
- [ ] **代码签名证书**——CI 已就绪；需要购买 EV 证书（彻底消除 SmartScreen 警告）
- [ ] 桌面端完整 RTL 镜像布局（阿拉伯语）
- [ ] 更多界面语言（欢迎贡献！）
- [ ] 按套餐的支付链接与更深入的支付服务商集成
- [ ] 会员端更深入的 PWA 离线支持

## 🤝 贡献

GymFlow 基于 MIT 许可证，**全世界的开发者都欢迎**使用、派生、改进并把改进推回仓库。请阅读 [CONTRIBUTING.md](CONTRIBUTING.md) 了解开发设置与约定，以及我们的[行为准则](CODE_OF_CONDUCT.md)——友善、互助。

想法、bug 报告与功能请求：使用模板[创建 Issue](https://github.com/userkxm00/gym/issues)。

## 🔒 安全

发现漏洞？请遵循 [SECURITY.md](SECURITY.md)——仅通过私密渠道报告，切勿公开开 Issue。健身房老板：请把 `service_role` 密钥当作主密码对待。

## 📄 许可证

以 **MIT 许可证**发布——见 [LICENSE](LICENSE)。可免费用于个人与商业用途、修改与分发。

## 🙏 致谢

由 [Rust](https://www.rust-lang.org)、[Slint](https://slint.dev)、[SQLite](https://sqlite.org)、[Supabase](https://supabase.com) 和 [Next.js](https://nextjs.org) 构建。感谢每一位相信软件应当免费、开放、对离线友好的贡献者与健身房老板。

<p align="center">
  为全世界的健身房用 ❤️ 制作——如果 GymFlow 对你的健身房有帮助，<strong>给仓库点 ⭐</strong>！
</p>
