package com.opensmartdeck.protocol;

import org.json.JSONException;
import org.json.JSONObject;

public class SensorsData {
    public final Double cpuUsage;
    public final Double cpuTemperature;
    public final Double gpuUsage;
    public final Double gpuTemperature;
    public final Double ramUsage;
    public final Long ramUsedMb;
    public final Long ramTotalMb;
    public final Double diskUsage;
    public final Long networkDownloadBps;
    public final Long networkUploadBps;

    public SensorsData(Double cpuUsage, Double cpuTemperature, Double gpuUsage, Double gpuTemperature,
                        Double ramUsage, Long ramUsedMb, Long ramTotalMb, Double diskUsage,
                        Long networkDownloadBps, Long networkUploadBps) {
        this.cpuUsage = cpuUsage;
        this.cpuTemperature = cpuTemperature;
        this.gpuUsage = gpuUsage;
        this.gpuTemperature = gpuTemperature;
        this.ramUsage = ramUsage;
        this.ramUsedMb = ramUsedMb;
        this.ramTotalMb = ramTotalMb;
        this.diskUsage = diskUsage;
        this.networkDownloadBps = networkDownloadBps;
        this.networkUploadBps = networkUploadBps;
    }

    private static void putNullable(JSONObject obj, String key, Object value) throws JSONException {
        obj.put(key, value == null ? JSONObject.NULL : value);
    }

    private static Double getNullableDouble(JSONObject obj, String key) throws JSONException {
        return obj.isNull(key) || !obj.has(key) ? null : obj.getDouble(key);
    }

    private static Long getNullableLong(JSONObject obj, String key) throws JSONException {
        return obj.isNull(key) || !obj.has(key) ? null : obj.getLong(key);
    }

    public JSONObject toJson() throws JSONException {
        JSONObject obj = new JSONObject();
        putNullable(obj, "cpu_usage", cpuUsage);
        putNullable(obj, "cpu_temperature", cpuTemperature);
        putNullable(obj, "gpu_usage", gpuUsage);
        putNullable(obj, "gpu_temperature", gpuTemperature);
        putNullable(obj, "ram_usage", ramUsage);
        putNullable(obj, "ram_used_mb", ramUsedMb);
        putNullable(obj, "ram_total_mb", ramTotalMb);
        putNullable(obj, "disk_usage", diskUsage);
        putNullable(obj, "network_download_bps", networkDownloadBps);
        putNullable(obj, "network_upload_bps", networkUploadBps);
        return obj;
    }

    public static SensorsData fromJson(JSONObject obj) throws JSONException {
        return new SensorsData(
                getNullableDouble(obj, "cpu_usage"),
                getNullableDouble(obj, "cpu_temperature"),
                getNullableDouble(obj, "gpu_usage"),
                getNullableDouble(obj, "gpu_temperature"),
                getNullableDouble(obj, "ram_usage"),
                getNullableLong(obj, "ram_used_mb"),
                getNullableLong(obj, "ram_total_mb"),
                getNullableDouble(obj, "disk_usage"),
                getNullableLong(obj, "network_download_bps"),
                getNullableLong(obj, "network_upload_bps")
        );
    }
}
