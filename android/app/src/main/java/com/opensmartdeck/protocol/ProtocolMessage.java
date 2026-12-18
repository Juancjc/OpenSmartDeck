package com.opensmartdeck.protocol;

import org.json.JSONException;
import org.json.JSONObject;

public interface ProtocolMessage {
    String type();
    JSONObject toJson() throws JSONException;
}
