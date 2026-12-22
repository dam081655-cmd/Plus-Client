package org.levimc.launcher.ui.activities;

import android.app.Activity;
import android.content.Intent;
import android.graphics.*;
import android.os.Bundle;
import android.os.SystemClock;
import android.view.MotionEvent;
import android.view.View;
import android.widget.Toast;

/** Menu awal Plus+ Client: loading, logo, lalu Main / Opsi / Plugin. */
public class PlusActivity extends Activity {
    private static final int BLUE = 0xFF0C6EFD;
    private static final String[] ITEMS = {"Main", "Opsi", "Plugin"};

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        setContentView(new Menu());
    }

    @Override
    public void onWindowFocusChanged(boolean focus) {
        super.onWindowFocusChanged(focus);
        if (focus) getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_FULLSCREEN
                | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY);
    }

    private void choose(int i) {
        if (i == 2) {
            Toast.makeText(this, "Plugin: segera hadir", Toast.LENGTH_SHORT).show();
            return;
        }
        Intent intent = new Intent(this, MainActivity.class);
        if (i == 0) intent.putExtra("PLUS_PLAY", true);
        startActivity(intent);
    }

    // 0 sampai 1 di antara detik a dan b, halus
    private static float ease(float t, float a, float b) {
        float x = Math.max(0, Math.min(1, (t - a) / (b - a)));
        return x * x * (3 - 2 * x);
    }

    private class Menu extends View {
        private final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
        private final long start = SystemClock.uptimeMillis();
        private final Bitmap logo;
        private int selected = 0, pressed = -1;

        Menu() {
            super(PlusActivity.this);
            p.setTypeface(Typeface.createFromAsset(getAssets(), "plus/font.ttf"));
            Bitmap raw;
            try {
                raw = BitmapFactory.decodeStream(getAssets().open("plus/logo.png"));
            } catch (java.io.IOException e) {
                throw new RuntimeException(e);
            }
            int w = raw.getWidth(), h = raw.getHeight();
            int[] px = new int[w * h];
            raw.getPixels(px, 0, w, 0, 0, w, h);
            // latar hitam ikon dibuat transparan
            for (int i = 0; i < px.length; i++) px[i] = ((px[i] & 0xFF) << 24) | (BLUE & 0xFFFFFF);
            logo = Bitmap.createBitmap(px, w, h, Bitmap.Config.ARGB_8888);
        }

        private void text(Canvas c, String s, float x, float y, float size, int color, float alpha, Paint.Align align) {
            p.setShader(null);
            p.setColor(color);
            p.setAlpha((int) (255 * alpha));
            p.setTextSize(size);
            p.setTextAlign(align);
            c.drawText(s, x, y - (p.ascent() + p.descent()) / 2, p);
        }

        @Override
        protected void onDraw(Canvas c) {
            float t = (SystemClock.uptimeMillis() - start) / 1000f;
            float u = getHeight() / 400f, w = getWidth() / u, cx = w / 2, cy = 200;
            c.save();
            c.scale(u, u);
            p.setAlpha(255);
            p.setShader(new LinearGradient(0, 0, 0, 400, 0xFF040814, 0xFF0A1C3C, Shader.TileMode.CLAMP));
            c.drawRect(0, 0, w, 400, p);
            p.setShader(null);

            // logo: tengah -> geser kiri -> pojok kiri atas
            float slide = ease(t, 2.6f, 3.2f), fly = ease(t, 4.2f, 4.9f);
            float x = cx - 95 * slide, y = cy;
            x += (50 - x) * fly;
            y += (50 - y) * fly;
            float half = (120 - 66 * fly) / 2;
            p.setAlpha(255);
            c.drawBitmap(logo, null, new RectF(x - half, y - half, x + half, y + half), p);

            float bar = 1 - ease(t, 2.3f, 2.6f);
            if (bar > 0) {
                float fill = 0.25f * ease(t, 0.1f, 1.2f) + 0.75f * ease(t, 1.4f, 2.2f);
                p.setColor(0xFF505050);
                p.setAlpha((int) (255 * bar));
                c.drawRoundRect(cx - 78, 283, cx + 78, 291, 4, 4, p);
                p.setColor(BLUE);
                p.setAlpha((int) (255 * bar));
                c.drawRoundRect(cx - 78, 283, cx - 78 + 156 * fill, 291, 4, 4, p);
            }
            float title = ease(t, 2.8f, 3.3f) * (1 - ease(t, 4.2f, 4.6f));
            if (title > 0) text(c, "Plus+ Client", cx - 30, cy, 34, Color.WHITE, title, Paint.Align.LEFT);

            float menu = ease(t, 4.7f, 5.3f);
            if (menu > 0) {
                text(c, "Plus+ Client", 8, 12, 11, Color.GRAY, menu, Paint.Align.LEFT);
                text(c, "TIDAK BERAFILIASI DENGAN MOJANG AB", 12, 388, 11, Color.GRAY, menu, Paint.Align.LEFT);
                text(c, "Player", w - 24, 28, 20, Color.WHITE, menu, Paint.Align.RIGHT);
                text(c, "Selamat datang!", w - 24, 50, 12, Color.GRAY, menu, Paint.Align.RIGHT);
                for (int i = 0; i < ITEMS.length; i++) {
                    float iy = 180 + i * 48 + (1 - menu) * (14 + i * 10);
                    boolean on = selected == i;
                    if (on) {
                        p.setColor(BLUE);
                        p.setAlpha((int) ((pressed == i ? 110 : 55) * menu));
                        c.drawRoundRect(30, iy - 20, 210, iy + 20, 12, 12, p);
                        p.setColor(BLUE);
                        p.setAlpha((int) (255 * menu));
                        c.drawRoundRect(30, iy - 12, 35, iy + 12, 3, 3, p);
                    }
                    text(c, ITEMS[i], on ? 54 : 44, iy, 24, on ? 0xFF6AA8FF : Color.WHITE, menu, Paint.Align.LEFT);
                }
            }
            c.restore();
            if (t < 5.4f) postInvalidateOnAnimation();
        }

        @Override
        public boolean onTouchEvent(MotionEvent e) {
            if (SystemClock.uptimeMillis() - start < 5300) return true;
            float u = getHeight() / 400f, x = e.getX() / u, y = e.getY() / u;
            int hit = -1;
            for (int i = 0; i < ITEMS.length; i++)
                if (x >= 30 && x <= 210 && Math.abs(y - (180 + i * 48)) <= 22) hit = i;
            if (e.getAction() == MotionEvent.ACTION_DOWN) {
                pressed = hit;
                if (hit >= 0) selected = hit;
            } else if (e.getAction() == MotionEvent.ACTION_UP) {
                if (hit >= 0 && hit == pressed) choose(hit);
                pressed = -1;
            } else if (e.getAction() == MotionEvent.ACTION_CANCEL) {
                pressed = -1;
            }
            invalidate();
            return true;
        }
    }
}
