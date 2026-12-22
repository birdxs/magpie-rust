package io.kestrel.companion;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.widget.*;
import java.net.InetAddress;

public class Main extends Activity {
    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        LinearLayout layout = new LinearLayout(this);
        layout.setOrientation(LinearLayout.VERTICAL);
        layout.setPadding(48, 96, 48, 48);
        TextView title = new TextView(this);
        title.setText("Kestrel Companion");
        title.setTextSize(26);
        layout.addView(title);
        TextView info = new TextView(this);
        info.setText("Scan the QR code in your default browser first. Enter the same private IPv4 address to reopen the dashboard in that browser.");
        layout.addView(info);
        EditText host = new EditText(this);
        host.setHint("192.168.1.10");
        host.setSingleLine(true);
        host.setText(getPreferences(0).getString("host", ""));
        layout.addView(host);
        Button open = new Button(this);
        open.setText("Open HTTPS dashboard · 9443");
        open.setOnClickListener(view -> {
            String ip = host.getText().toString().trim();
            try {
                if (!ip.matches("[0-9]{1,3}(\\.[0-9]{1,3}){3}")) throw new IllegalArgumentException();
                InetAddress addr = InetAddress.getByName(ip);
                if (!addr.isSiteLocalAddress() || !ip.equals(addr.getHostAddress())) throw new IllegalArgumentException();
                startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse("https://" + ip + ":9443/")));
                getPreferences(0).edit().putString("host", ip).apply();
            } catch (Exception e) {
                host.setError("Check your LAN address and browser");
            }
        });
        layout.addView(open);
        setContentView(layout);
    }
}
