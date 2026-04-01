# stream-reduce

Real-time streaming log aggregator with sliding window statistics. Like Prometheus, but for your command line.

## 1. 如何启动

```bash
# 构建并启动
docker compose up --build -d

# 或者本地编译运行
cargo build --release
```

## 2. 使用说明

stream-reduce 从 Stdin 读取日志流，使用正则表达式提取数值，并在滑动时间窗口内计算实时统计指标。

**基本用法：**

```bash
# 从日志文件实时读取
tail -f /var/log/app.log | ./target/release/stream-reduce --pattern "latency=(?P<val>\d+)" --window 60

# 指定统计指标
echo "time=100" | ./target/release/stream-reduce --pattern "time=(?P<val>\d+)" --stats p99,count,avg
```

**参数说明：**

| 参数 | 说明 | 默认值 |
|------|------|--------|
| `--pattern` | 正则表达式，必须包含 `(?P<val>...)` 捕获组 | 必填 |
| `--window` | 滑动窗口大小（秒） | 10 |
| `--stats` | 统计指标列表（逗号分隔） | count,avg,p50,p90,p99 |

**支持的统计指标：**
- `count` - 数据点总数
- `avg` / `mean` - 平均值
- `min` - 最小值
- `max` - 最大值
- `p50` - 第 50 百分位
- `p90` - 第 90 百分位
- `p99` - 第 99 百分位

## 3. 服务列表及API说明

本项目为 CLI 工具，不提供 HTTP API 服务。

**CLI 接口：**

```bash
# 查看帮助
stream-reduce --help

# 查看版本
stream-reduce --version

# 标准运行
cat logs.txt | stream-reduce --pattern "time=(?P<val>\d+)"
```

**Docker 运行：**

```bash
# 交互模式
docker run -i stream-reduce:latest --pattern "latency=(?P<val>\d+)"

# 从文件输入
cat access.log | docker run -i stream-reduce:latest --pattern "time=(?P<val>\d+)" --window 30
```

## 4. 测试账号

本项目为 CLI 工具，无需账号认证。

## 5. 题目内容

编写一个名为 `stream-reduce` 的 CLI 工具。

**核心价值**：它就像是"命令行的 Prometheus"，从 Stdin 读取日志流，实时计算并打印过去 N 秒的统计指标。

**技术要求**：
- 多线程管道架构（Ingest → Parse → Aggregate → Output）
- 基于 hdrhistogram 的 O(1) 百分位计算（禁止 Vec 排序）
- VecDeque 实现的滑动窗口机制
- 跨平台支持（Windows, macOS, Linux）

## 6. 项目结构

```
stream-reduce/
├── Cargo.toml              # 依赖配置
├── Cargo.lock              # 依赖锁定
├── Dockerfile              # 多阶段构建（支持 ARM64/AMD64）
├── docker-compose.yml      # Docker Compose 配置
├── README.md               # 项目说明
├── src/
│   ├── main.rs             # CLI 入口 & 参数解析
│   ├── metrics.rs          # WindowHistogram 核心实现
│   ├── parser.rs           # Regex 解析器
│   └── pipeline.rs         # 多线程管道 & 信号处理
├── tests/
│   └── smoke_test.sh       # 冒烟测试脚本
└── docs/
    ├── Requirements.md     # 需求规格
    ├── Roadmap.md          # 开发路线图
    ├── QA_Record.md        # 测试记录
    ├── AuditReport.md      # 审计报告
    └── SelfTestReport.md   # 自测报告
```

## 7. API 模拟与切换指南

本项目为纯本地 CLI 工具，不涉及外部 API 调用，因此无需 Mock/真实 API 切换配置。

**核心依赖说明：**

| Crate | 用途 | 说明 |
|-------|------|------|
| `hdrhistogram` | 高精度直方图 | 提供 O(1) 百分位计算 |
| `crossbeam-channel` | 线程通信 | 无锁高性能通道 |
| `regex` | 正则匹配 | 提取日志中的数值 |
| `clap` | CLI 解析 | 命令行参数处理 |
| `ctrlc` | 信号处理 | 优雅退出支持 |
| `crossterm` | 终端控制 | 清屏与光标管理 |

**扩展指南：**

如需添加新的统计指标，修改以下文件：
1. `src/metrics.rs` - 在 `StatsSnapshot` 结构体中添加字段
2. `src/metrics.rs` - 在 `snapshot()` 方法中计算新指标
3. `src/pipeline.rs` - 在 `render_stats()` 中添加渲染逻辑
4. `src/main.rs` - 在 `valid_stats` 数组中添加新指标名称
