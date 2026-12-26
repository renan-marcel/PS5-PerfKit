// SPDX-License-Identifier: MIT OR Apache-2.0
namespace PerfKit.Studio.Contracts;

/// <summary>
/// Stable contract DTOs consumed by Performance Studio from the Rust analyzer/CLI.
/// Statistical calculations (percentiles, MAD, A/B verdicts) live exclusively in
/// the Rust analysis core and are never duplicated in C#.
/// </summary>
public enum AnalyzerVerdict
{
    Improved,
    Regressed,
    Stable,
    Inconclusive,
    Incompatible
}

public sealed record SessionMetadataDto(
    string SessionId,
    string SchemaVersion,
    string BuildId,
    string? CommitSha,
    string? SdkSha,
    string? VulkanSha,
    string Hardware,
    string? Firmware,
    string Driver,
    string Scenario,
    string InstrumentationMode,
    string ClockSource,
    string ClockDomain,
    ulong? ClockFrequencyHz,
    ulong DroppedEvents);

public sealed record FramePacingSummaryDto(
    string Scenario,
    uint TargetFps,
    ulong SampleCount,
    double? AverageFps,
    double? OnePercentLowFps,
    double? PointOnePercentLowFps,
    double? P50Ms,
    double? P90Ms,
    double? P95Ms,
    double? P99Ms,
    double? P999Ms,
    double? MadMs,
    ulong BudgetViolations,
    ulong StutterCount,
    ulong MicrostutterCount,
    ulong MaxConsecutiveSlowFrames,
    IReadOnlyList<string> Warnings);

public sealed record ComparisonSummaryDto(
    string Scenario,
    string BaselineBuildId,
    string CandidateBuildId,
    AnalyzerVerdict Verdict,
    double? FrameP50DeltaPct,
    double? FrameP99DeltaPct,
    double? GpuP50DeltaPct,
    double? CpuP50DeltaPct,
    long? MemoryDeltaBytes,
    IReadOnlyList<string> Reasons);

public interface IAnalyzerBridge
{
    string ExpectedSchemaVersion { get; }
    Task<SessionMetadataDto> LoadSessionAsync(string filePath, CancellationToken cancellationToken = default);
    Task<FramePacingSummaryDto> LoadFramePacingReportAsync(string filePath, CancellationToken cancellationToken = default);
    Task<ComparisonSummaryDto> LoadComparisonReportAsync(string filePath, CancellationToken cancellationToken = default);
}

public interface IBenchmarkImporter
{
    Task<IReadOnlyList<SessionMetadataDto>> DiscoverAsync(string rootDirectory, CancellationToken cancellationToken = default);
}
