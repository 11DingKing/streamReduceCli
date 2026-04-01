# Requirements: stream-reduce CLI

## 1. 项目概述

**名称**: `stream-reduce`  
**定位**: 命令行的 Prometheus —— 从 Stdin 读取日志流，实时计算并打印过去 N 秒的统计指标。  
**平台**: Windows, macOS, Linux (标准 Userspace 代码，无 OS 特殊 API)

---

## 2. 功能需求

### 2.1 核心功能
| ID | 功能 | 描述 |
|----|------|------|
| F-01 | 流式读取 | 从 Stdin 逐行读取日志数据 |
| F-02 | 正则提取 | 使用用户指定的 Regex 提取目标数值 |
| F-03 | 滑动窗口聚合 | 基于时间窗口（默认 10s）计算统计指标 |
| F-04 | 实时输出 | 每秒刷新终端显示当前统计摘要 |
| F-05 | 优雅退出 | 支持 Ctrl+C 信号处理 |

### 2.2 统计指标
| 指标 | 说明 |
|------|------|
| `count` | 窗口内匹配的数据点总数 |
| `avg` | 平均值 |
| `min` | 最小值 |
| `max` | 最大值 |
| `p50` | 第 50 百分位 |
| `p90` | 第 90 百分位 |
| `p99` | 第 99 百分位 |

### 2.3 命令行参数
| 参数 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `--pattern` | String | 必填 | 正则表达式，需包含命名捕获组 `(?P<val>...)` |
| `--window` | u64 | 10 | 滑动窗口大小（秒） |
| `--stats` | String | "count,avg,p99" | 逗号分隔的统计指标列表 |

---

## 3. 技术约束

### 3.1 算法硬约束
- **禁止**: 将所有数值存入 `Vec<f64>` 并排序计算百分位（O(N log N) 不可接受）
- **必须**: 使用 `hdrhistogram` crate 实现 O(1) 空间/时间复杂度的百分位计算
- **必须**: 使用环形缓冲区/VecDeque 维护每秒的 Histogram，支持窗口滚动

### 3.2 多线程架构
```
Thread A (Ingest)  ─┬─► Channel ─► Thread B (Parse)
                   │
Thread B (Parse)   ─┬─► Channel ─► Thread C (Aggregate)
                   │
Thread C (Aggregate) ─┬─► Shared State ─► Thread D (Output)
```

### 3.3 依赖清单
| Crate | 用途 |
|-------|------|
| `clap` | CLI 参数解析 |
| `regex` | 正则表达式匹配 |
| `crossbeam-channel` | 线程间无锁通信 |
| `hdrhistogram` | 高精度直方图（核心） |
| `ctrlc` | 信号处理 |
| `crossterm` | 终端 UI 控制 |

---

## 4. 交付标准

### 4.1 Docker Delivery
- Multi-stage Dockerfile 构建静态二进制
- 支持 `linux/amd64` 和 `linux/arm64` 架构
- `docker-compose.yml` 提供示例运行方式

### 4.2 代码质量
- 包含 `#[cfg(test)]` 单元测试模块
- 覆盖核心 Histogram 逻辑和 Parser 逻辑
- 所有 public 函数包含 `Result` 错误处理

---

## 5. 使用示例

```bash
# 基本用法
tail -f access.log | stream-reduce --pattern "time=(?P<val>\d+)" --window 60 --stats p99,count,avg

# Docker 用法
docker run -i stream-reduce --pattern "latency=(?P<val>\d+)" --window 30 < /var/log/app.log
```

---

## 6. 文件结构

```
stream-reduce/
├── Cargo.toml
├── Dockerfile
├── docker-compose.yml
├── src/
│   ├── main.rs          # CLI 入口 & 参数解析
│   ├── metrics.rs       # WindowHistogram 核心实现
│   ├── parser.rs        # Regex 解析器
│   └── pipeline.rs      # 多线程管道 & 信号处理
└── docs/
    ├── Requirements.md
    └── Roadmap.md
```
