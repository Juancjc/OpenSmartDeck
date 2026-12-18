package com.opensmartdeck.protocol;

import org.json.JSONException;
import org.json.JSONObject;

public class HelloMessage implements ProtocolMessage {
    public final int protocolVersion;
    public final DeviceInfo device;

    public HelloMessage(int protocolVersion, DeviceInfo device) {
        this.protocolVersion = protocolVersion;
        this.device = device;
    }

    @Override
    public String type() {
        return "hello";
    }

    @Override
    public JSONObject toJson() throws JSONException {
        JSONObject obj = new JSONObject();
        obj.put("type", type());
        obj.put("protocol_version", protocolVersion);
        obj.put("device", device.toJson());
        return obj;
    }

    public static HelloMessage fromJson(JSONObject obj) throws JSONException {
        return new HelloMessage(obj.getInt("protocol_version"), DeviceInfo.fromJson(obj.getJSONObject("device")));
    }
}
