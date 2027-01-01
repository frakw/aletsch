package aletsch.app;

import android.content.Context;
import android.content.res.ColorStateList;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;

/** The colours of the logo, light and dark, and the parts the screens are made of. */
final class Look {
    static final int MATCH = ViewGroup.LayoutParams.MATCH_PARENT;
    static final int WRAP = ViewGroup.LayoutParams.WRAP_CONTENT;
    static final int LEFT = 3;
    static final int MIDDLE = 17;
    static final int UPRIGHT = 16;

    final Context context;
    final boolean dark;
    private final float density;
    /** Behind everything, on the cards, and on what stands on a card. */
    final int ground;
    final int card;
    final int well;
    final int ink;
    final int soft;
    final int line;
    final int terra;
    final int onTerra;
    final int good;

    Look(Context context) {
        this.context = context;
        dark = Settings.dark(context);
        density = context.getResources().getDisplayMetrics().density;
        ground = dark ? 0xff1b1512 : 0xfff7f2ee;
        card = dark ? 0xff2a211d : 0xfffffdfb;
        well = dark ? 0xff3a2f29 : 0xfff3e9e2;
        ink = dark ? 0xfff5ece6 : 0xff2a211d;
        soft = dark ? 0xffbcaca2 : 0xff6f625b;
        line = dark ? 0xff43372f : 0xffe6dbd3;
        terra = dark ? 0xffdd957a : 0xffb86248;
        onTerra = dark ? 0xff2a1610 : 0xffffffff;
        good = dark ? 0xff9cc7a6 : 0xff3f7350;
    }

    int dp(double size) {
        return (int) Math.round(size * density);
    }

    GradientDrawable shape(int colour, double corner, int edge) {
        GradientDrawable shape = new GradientDrawable();
        shape.setColor(colour);
        shape.setCornerRadius(dp(corner));
        if (edge != 0) {
            shape.setStroke(Math.max(1, dp(1)), edge);
        }
        return shape;
    }

    /** The same, answering to a finger. */
    RippleDrawable pressed(int colour, double corner, int edge, int wave) {
        return new RippleDrawable(ColorStateList.valueOf(wave & 0xffffff | 0x33000000),
                shape(colour, corner, edge), shape(0xffffffff, corner, 0));
    }

    TextView text(String words, double size, int colour, boolean bold) {
        TextView view = new TextView(context);
        view.setText(words);
        view.setTextSize((float) size);
        view.setTextColor(colour);
        view.setLineSpacing(0, 1.15f);
        if (bold) {
            view.setTypeface(Typeface.DEFAULT_BOLD);
        }
        return view;
    }

    /** `main` for what is to be done next, else one of the quieter ones. */
    Button button(String words, boolean main, View.OnClickListener pressed) {
        Button button = new Button(context);
        button.setText(words);
        button.setAllCaps(false);
        button.setTextSize(main ? 17 : 16);
        button.setTypeface(Typeface.DEFAULT_BOLD);
        button.setTextColor(main ? onTerra : terra);
        button.setBackground(main ? pressed(terra, 14, 0, onTerra) : pressed(well, 14, 0, terra));
        button.setPadding(dp(14), dp(11), dp(14), dp(11));
        button.setMinHeight(dp(52));
        button.setMinimumHeight(dp(52));
        button.setMinWidth(0);
        button.setStateListAnimator(null);
        button.setOnClickListener(pressed);
        return button;
    }

    ImageView logo(int size) {
        ImageView logo = new ImageView(context);
        logo.setImageResource(Ids.LOGO);
        logo.setImportantForAccessibility(2);
        logo.setLayoutParams(new LinearLayout.LayoutParams(dp(size), dp(size)));
        return logo;
    }

    /** A drawing to be pressed, in the colour of the words. */
    ImageView sign(int drawing, String words, View.OnClickListener pressed) {
        ImageView sign = new ImageView(context);
        sign.setImageResource(drawing);
        sign.setColorFilter(ink);
        sign.setContentDescription(words);
        sign.setPadding(dp(10), dp(10), dp(10), dp(10));
        sign.setBackground(pressed(ground, 22, 0, terra));
        sign.setOnClickListener(pressed);
        sign.setLayoutParams(new LinearLayout.LayoutParams(dp(44), dp(44)));
        return sign;
    }

    /** A small button for what is done now and then. */
    Button quiet(String words, View.OnClickListener pressed) {
        Button button = button(words, false, pressed);
        button.setTextSize(14);
        button.setPadding(dp(8), dp(6), dp(8), dp(6));
        button.setMinHeight(dp(44));
        button.setMinimumHeight(dp(44));
        return button;
    }

    LinearLayout column() {
        LinearLayout column = new LinearLayout(context);
        column.setOrientation(1);
        return column;
    }

    LinearLayout row() {
        LinearLayout row = new LinearLayout(context);
        row.setOrientation(0);
        row.setGravity(UPRIGHT);
        return row;
    }

    /** Room over `view`, which is as wide as what it is put into. */
    LinearLayout.LayoutParams under(double room) {
        LinearLayout.LayoutParams place = new LinearLayout.LayoutParams(MATCH, WRAP);
        place.topMargin = dp(room);
        return place;
    }

    /** An equal part of a row. */
    LinearLayout.LayoutParams part(double room) {
        LinearLayout.LayoutParams place = new LinearLayout.LayoutParams(0, WRAP, 1.0f);
        place.leftMargin = dp(room);
        return place;
    }
}
