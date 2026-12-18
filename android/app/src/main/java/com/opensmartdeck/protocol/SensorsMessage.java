package com.opensmartdeck.protocol;

import org.json.JSONException;
import org.json.JSONObject;

public class SensorsMessage implements ProtocolMessage {
    public final long timestamp;
    public final SensorsData data;

    public SensorsMessage(long timestamp, SensorsData data) {
        this.timestamp = timestamp;
        this.data = data;
    }

    @Override
    public String type() {
        return "sensors";
    }

    @Override
    public JSONObject toJson() throws JSONException {
        JSONObject obj = new JSONObject();
        obj.put("type", type());
        obj.put("timestamp", timestamp);
        obj.put("data", data.toJson());
        return obj;
    }

    public static SensorsMessage fromJson(JSONObject obj) throws JSONException {
        return new SensorsMessage(obj.getLong("timestamp"), SensorsData.fromJson(obj.getJSONObject("data")));
    }
}
