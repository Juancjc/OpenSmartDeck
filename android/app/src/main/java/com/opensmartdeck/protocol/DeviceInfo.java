package com.opensmartdeck.protocol;

import org.json.JSONException;
import org.json.JSONObject;

public class DeviceInfo {
    public final String model;
    public final String androidVersion;
    public final int apiLevel;
    public final int width;
    public final int height;
    public final int density;
    public final Orientation orientation;

    public DeviceInfo(String model, String androidVersion, int apiLevel, int width, int height,
                       int density, Orientation orientation) {
        this.model = model;
        this.androidVersion = androidVersion;
        this.apiLevel = apiLevel;
        this.width = width;
        this.height = height;
        this.density = density;
        this.orientation = orientation;
    }

    public JSONObject toJson() throws JSONException {
        JSONObject obj = new JSONObject();
        obj.put("model", model);
        obj.put("android_version", androidVersion);
        obj.put("api_level", apiLevel);
        obj.put("width", width);
        obj.put("height", height);
        obj.put("density", density);
        obj.put("orientation", orientation.wireValue());
        return obj;
    }

    public static DeviceInfo fromJson(JSONObject obj) throws JSONException {
        return new DeviceInfo(
                obj.getString("model"),
                obj.getString("android_version"),
                obj.getInt("api_level"),
                obj.getInt("width"),
                obj.getInt("height"),
                obj.getInt("density"),
                Orientation.fromWireValue(obj.getString("orientation"))
        );
    }
}
