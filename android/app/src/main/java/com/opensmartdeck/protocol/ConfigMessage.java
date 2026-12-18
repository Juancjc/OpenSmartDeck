package com.opensmartdeck.protocol;

import org.json.JSONException;
import org.json.JSONObject;

public class ConfigMessage implements ProtocolMessage {
    public final Orientation orientation;
    public final long refreshIntervalMs;

    public ConfigMessage(Orientation orientation, long refreshIntervalMs) {
        this.orientation = orientation;
        this.refreshIntervalMs = refreshIntervalMs;
    }

    @Override
    public String type() {
        return "config";
    }

    @Override
    public JSONObject toJson() throws JSONException {
        JSONObject obj = new JSONObject();
        obj.put("type", type());
        obj.put("orientation", orientation.wireValue());
        obj.put("refresh_interval_ms", refreshIntervalMs);
        return obj;
    }

    public static ConfigMessage fromJson(JSONObject obj) throws JSONException {
        return new ConfigMessage(Orientation.fromWireValue(obj.getString("orientation")), obj.getLong("refresh_interval_ms"));
    }
}
