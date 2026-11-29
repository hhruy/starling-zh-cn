# Starling 启动器简体中文补丁（v0.9.0）+ 云端一键构建

把 [starling-client/starling](https://github.com/starling-client/starling) v0.9.0 的**启动器界面**汉化成简体中文，
并附一个 GitHub Actions 工作流：不用在本机装 Rust / Android NDK，点一下就在云端编译出可安装的 APK。

> Starling（原 Horizon Android）是用 Rust + Vulkan 写的 Minecraft Java 安卓客户端。
> 它的启动器界面文案是写死在 Rust 源码里的英文字面量，字体也只有拉丁字形，
> 所以只能改源码重新编译——改 APK 里的 `.so` 不可行。

---

## 一、怎么用（约 1.5～2.5 小时，全自动）

1. **建一个你自己的 GitHub 仓库**（建议 public，Actions 不计分钟数）。
   - 网页上传：仓库页 → `Add file` → `Upload files`，把本目录里的**全部文件**
     （含 `.github` 文件夹和 `debug.keystore`）拖进去。
   - 若 `.github` 目录没被传上去，用 `Add file` → `Create new file`，
     文件名填 `.github/workflows/build-apk.yml`，把本目录同名文件的内容粘进去。
   - 也可以用 GitHub Desktop：克隆空仓库 → 把文件拷进去 → 提交推送（最稳）。
2. 仓库页 → **Actions** 标签 → 左侧 **Build Chinese launcher APK** → 右侧 **Run workflow**。
   参数保持默认即可（`arm64-v8a` / `fast` / `release`），点绿色按钮。
3. 等构建跑完（首次约 1.5～2.5 小时，云端 4 核机器），在**该次运行页面底部**的
   `Artifacts` 里下载 **starling-zh-cn-arm64-v8a-release**，解压得到
   `starling-0.9.0-arm64-v8a.apk`，传到手机安装。

> 手机上装 APK 需要允许「安装未知来源应用」。

### 装哪个身份？

| 选项 | 包名 | 说明 |
|---|---|---|
| `release`（默认） | `io.github.juanluci.starling` | 替换官方版。**装之前要先卸载官方 Starling**：签名不同，不能覆盖安装。数据目录和官方版一致。 |
| `preview` | `…starling.preview` | 与官方版共存，可以两个都装、对比英文/中文。但它有独立的数据目录，**游戏文件（资源）要在预览版里重新准备一次**。 |
| `dev` | `…starling.dev` | 同上，开发者版身份。 |

构建用的是本目录里固定的调试签名（`debug.keystore`，别名 `horizon-debug`，口令 `android`），
所以以后重新构建的 APK **可以直接覆盖安装**上一个。这是公开的调试密钥，仅供自用，别拿它发布正式版本。

---

## 二、目录里都是什么

```
.github/workflows/build-apk.yml          GitHub Actions 工作流（拉 v0.9.0 → 打补丁 → 编译 → 传 APK）
patches/android_control_theme.rs         文本绘制入口的改动（本地化、中文回退字体、字偶距、截断测量）
patches/client_lib.rs                    注册 launcher_i18n 模块（改一行）
files/…/src/launcher_i18n.rs             新的翻译模块：按英文原文查表，查不到就原样显示英文
files/…/assets/lang/zh_cn_launcher.json  215 条中英对照词表
files/…/assets/fonts/NotoSansSC-Regular-subset.otf  中文字体子集（507 个字符，OFL 1.1）
tools/apply_patch.py                     打补丁的小脚本（不依赖 git / patch 命令）
debug.keystore                           固定签名用的调试密钥
```

原理：`Ui::measure`、`Ui::text_line`、`Ui::fit_text` 是启动器所有文字测量与绘制（含截断省略号）
的必经之路，在这里把英文原文换成中文，宽度也按中文和实际字体来算，所以布局不会错位；
Geist 字体没有字形时自动回退到 Noto Sans SC 子集来画汉字。

---

## 三、我相对原始补丁（`Starling-zh-CN-patch.zip`）改了什么

原始补丁是在手机上写的、**没有编译验证过**，直接放进 CI 会编译失败。修了 3 处：

1. **模块挂错了 crate（编译不过）。**
   `android_control_theme.rs` 属于 **horizon-client-lib** 这个 crate（它的 crate 根是
   `crates/horizon-client/src/client_lib.rs`），而 `ha_launcher` 是 **horizon-client** 那个 crate 的模块，
   前者看不见后者。原补丁在 `android_control_theme.rs` 里写 `crate::ha_launcher::i18n::localize(text)`，
   会报 unresolved module。改为把翻译模块作为 `launcher_i18n` 注册进 `client_lib.rs`，
   调用改成 `crate::launcher_i18n::localize(text)`；原补丁对 `ha_launcher/mod.rs` 的改动随之不再需要。
2. **`include_bytes!` 路径多了一级（编译不过）。**
   该宏按**所在文件**解析相对路径：`src/android_control_theme.rs` 里的 `../../assets/fonts/…`
   会指到 `crates/assets/…`（不存在），应为 `../assets/fonts/…`。`i18n.rs` 挪到 `src/launcher_i18n.rs`
   后同样改为 `../assets/lang/…`。
3. **长文案截断后翻译不生效（能用但不好看）。**
   `Ui::fit_text` 先用英文字宽把文案截成 `"...英文..."` 再绘制，截断后的字符串和词表 key 对不上，
   于是永远显示英文——设置页里那些「Automatically jump when walking up 1-block terrain steps」
   这类长说明最容易中招。改为先查表再按中文（含回退字体）的字宽截断。

---

## 四、验证情况（在写这份包时实际做过的）

- ✅ 两个补丁用 v0.9.0 的**原始文件**验证过可以干净应用（8 个 hunk，逐行上下文匹配）。
- ✅ 把改动过的 `pick` / `scale_of` / `glyph` / `measure` / `text_line` / `fit_text` 连同真实
  `ab_glyph 0.2.32` 放进一个最小 crate，用 Rust 1.99.1（edition 2024）跑 `cargo check --all-targets`：
  类型与借用检查通过。
- ✅ 词表 215 条里有 207 条能在 `launcher_pages.rs` / `launcher.rs` 里找到**完全一致**的字符串字面量
  （其余在别的文件），说明 key 对得上，不会白翻。
- ✅ 字体子集覆盖词表的**全部**字符（cmap 共 507 个码位，0 缺失）。字体是 CFF2 可变字体，
  ab_glyph 默认开启的 `variable-fonts` feature 会使 ttf-parser 走 CFF2 轮廓，能正常栅格化。
- ⚠️ 本机没有 Android NDK / MSVC，**没有做完整的 Android 编译和真机运行**；这一步留给上面的 CI。

---

## 五、已知限制（补丁本身的能力边界）

- 词表 **215 条**：覆盖侧栏、顶部按钮、设置主页卡片、诊断/遥测页、文件管理器对话框、常用按钮等；
  `format!` 拼出来的动态文案（如 “Installed 3 mods”）和部分二级页面长句仍是英文。
- 字体子集只含界面里用到的 **507 个字符**：中文界面的世界名 / 服务器名 / 玩家名里出现子集外的
  汉字会缺字形（显示为空白或方块）。要支持任意中文输入得换更大子集（常用 3500 字约 1.5 MB）。
- 只改**启动器界面**；游戏内（Minecraft）的中文由它自己的 `assets/horizon/lang/zh_cn.json` 负责。
- 想临时看英文原文：启动时设置环境变量 `STARLING_UI_LANG=en`（需要能控制应用环境，一般用不到）。

---

## 六、常见问题

**Actions 页面没有 “Run workflow” 按钮？**
工作流文件没传上去。确认仓库里有 `.github/workflows/build-apk.yml`（网页上传时 `.github`
这种点开头的目录容易漏）；第一次用 Actions 还需要在 Actions 页点一下
“I understand my workflows, go ahead and enable them”。

**构建在 checkout / sdkmanager / rustup 这几步失败了？**
基本都是网络抖动（下载 GitHub 源码、Android NDK、Rust 工具链）。重新 Run workflow 一次即可。

**装的时候提示“应用未安装 / 与已有应用签名冲突”？**
默认 `release` 身份和官方版同包名但签名不同，**必须先卸载官方 Starling** 再装；
想保留官方版就选 `preview`。另外确认手机架构：绝大多数手机选 `arm64-v8a`。

**装上了但界面还是英文？**
先确认装的是这次构建的 APK（`preview` 的 versionName 会带 `-preview.<commit>`）。
再确认词表里有没有这条文案——没覆盖的字符串本来就保持英文。

**想加/改翻译？**
改 `files/crates/horizon-client/assets/lang/zh_cn_launcher.json`（键要和代码里的英文原文完全一致），
重新跑一次工作流即可。新增词条如果用到子集外的汉字，需要重做字体子集：

```bash
pip install fonttools
python3 -c "
import json
from fontTools import subset
from fontTools.ttLib import TTFont
chars = set(''.join(json.load(open('files/crates/horizon-client/assets/lang/zh_cn_launcher.json', encoding='utf-8')).values()))
chars |= {chr(c) for c in range(32, 127)}
font = TTFont('/path/to/NotoSansCJK-VF.otf.ttc', fontNumber=2)  # 2 = SC
opt = subset.Options(); opt.layout_features = ['*']; opt.name_IDs = ['*']; opt.notdef_outline = True
sub = subset.Subsetter(options=opt); sub.populate(text=''.join(sorted(chars))); sub.subset(font)
font.save('files/crates/horizon-client/assets/fonts/NotoSansSC-Regular-subset.otf')
"
```

**私有仓库会消耗 Actions 分钟数吗？**
会。免费额度 2000 分钟/月，一次 `fast` 构建大约 100～150 分钟。用 public 仓库不计分钟数（推荐）。

---

## 七、如果你有 Rust + Android NDK，也可以本机编译

```bash
git clone https://github.com/starling-client/starling.git
cd starling && git checkout v0.9.0
python3 /path/to/this/tools/apply_patch.py /path/to/this/patches/android_control_theme.rs .
python3 /path/to/this/tools/apply_patch.py /path/to/this/patches/client_lib.rs .
cp -r /path/to/this/files/. .
cp /path/to/this/debug.keystore target/android/debug.keystore   # 可选，固定签名
python3 packaging/android/build_apk.py --abi arm64-v8a --profile fast
# 产物：target/android/starling-0.9.0-arm64-v8a.apk（加 --preview / --dev 则是对应身份）
```

依赖和 CI 一致：JDK 25、Android SDK `build-tools;35.0.0` / `platforms;android-36` /
`ndk;28.2.13676358`、Rust 1.99.1（含 `rust-src` 和 `aarch64-linux-android` target）、
`cargo-ndk 3.5.4`。第一次 `fast` 编译建议 `CARGO_BUILD_JOBS=3` 并留出 swap，否则可能 OOM。

---

## 八、许可

- 补丁与词表：随 Starling（MIT）一起使用。
- `NotoSansSC-Regular-subset.otf` 来自 Noto Sans CJK SC，SIL Open Font License 1.1，允许子集化与再分发。
