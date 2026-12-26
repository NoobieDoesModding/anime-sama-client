package fr.animesama.mobile;

import android.app.AlertDialog;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.text.InputFilter;
import android.view.Gravity;
import android.widget.*;
import java.util.UUID;

final class Profiles {
    private static final int[] COLORS = {0xff2866c8,0xffbb3454,0xff067668,0xff7748bb,0xffab521c,0xff35647d};
    static String current(Screen s) {
        return s.getSharedPreferences("profiles",0).getString("active","main");
    }
    static String file(Screen s, String name) {
        return s.profile.equals("main") ? name : s.profile+"-"+name;
    }
    static SharedPreferences progress(Screen s) {
        return s.getSharedPreferences(file(s,"progress"),0);
    }
    private static String name(SharedPreferences p,String id) {
        return p.getString("name."+id,"Moi");
    }
    private static TextView avatar(MainActivity s,String id,int size) {
        SharedPreferences p=s.getSharedPreferences("profiles",0);
        String n=name(p,id);
        int color=COLORS[p.getInt("color."+id,0)];
        TextView v=s.button(n.substring(0,n.offsetByCodePoints(0,1)).toUpperCase(java.util.Locale.ROOT),color,Color.WHITE,null);
        v.setTextSize(size);
        s.pad(v,0,0);
        v.setContentDescription("Profil de "+n);
        return v;
    }
    static TextView switcher(MainActivity s) {
        TextView v=avatar(s,s.profile,19);
        v.setOnClickListener(t->show(s,false));
        return v;
    }
    static void show(MainActivity s,boolean launch) {
        SharedPreferences p=s.getSharedPreferences("profiles",0);
        String[] ids=p.getString("ids","main").split(",");
        LinearLayout root=s.box(false);
        s.pad(root,18,22);
        root.setBackgroundColor(s.BG);
        TextView title=s.text("Qui regarde ?",25,s.INK,true);
        title.setGravity(Gravity.CENTER);
        root.addView(title,s.size(-1,52));
        ScrollView scroll=new ScrollView(s);
        scroll.addView(root);
        AlertDialog dialog=new AlertDialog.Builder(s).setView(scroll).create();
        if(launch)dialog.setOnCancelListener(d->s.finish());
        LinearLayout row=null;
        for(int i=0;i<ids.length;i++){
            String id=ids[i];
            if(i%2==0){ row=s.box(true);root.addView(row,s.size(-1,-2)); }
            LinearLayout tile=s.box(false);
            tile.setGravity(Gravity.CENTER);
            s.pad(tile,4,10);
            row.addView(tile,s.share(-2));
            TextView face=avatar(s,id,32);
            face.setClickable(false);
            face.setFocusable(false);
            tile.addView(face,s.size(72,72));
            TextView n=s.text(name(p,id),16,id.equals(s.profile)?s.ACCENT:s.INK,true);
            n.setGravity(Gravity.CENTER);
            s.lines(n,1);
            tile.addView(n,s.size(-1,36));
            s.touch(tile,s.BG,16);
            tile.setOnClickListener(v->{
                dialog.dismiss();
                if(!id.equals(s.profile)) {
                    p.edit().putString("active",id).apply();
                    s.switchProfile();
                } else s.selectedProfile();
            });
            tile.setOnLongClickListener(v->{dialog.dismiss();edit(s,id,launch);return true;});
            s.enter(tile,40*i);
        }
        s.space(root,12);
        if(ids.length<COLORS.length)root.addView(s.button("+  Ajouter un profil",s.PANEL,s.ACCENT,v->{
            dialog.dismiss();edit(s,null,launch);
        }));
        root.addView(s.button("Modifier un profil",s.BG,s.INK,v->{
            dialog.dismiss();
            String[] names=new String[ids.length];
            for(int i=0;i<ids.length;i++) names[i]=name(p,ids[i]);
            new AlertDialog.Builder(s).setTitle("Modifier un profil").setItems(names,(d,i)->edit(s,ids[i],launch))
                .setOnCancelListener(d->show(s,launch)).show();
        }));
        dialog.show();
    }
    private static void edit(MainActivity s,String old,boolean launch){
        SharedPreferences p=s.getSharedPreferences("profiles",0);
        String ids=p.getString("ids","main");
        String id=old==null?UUID.randomUUID().toString():old;
        int[] selected={p.getInt("color."+id,ids.split(",").length%COLORS.length)};
        LinearLayout form=s.box(false);
        s.pad(form,18,10);
        EditText input=new EditText(s);
        input.setSingleLine();
        input.setHint("Prénom ou pseudo");
        input.setFilters(new InputFilter[]{new InputFilter.LengthFilter(20)});
        if(old!=null)input.setText(name(p,id));
        form.addView(input);
        LinearLayout colors=s.box(true);
        form.addView(colors);
        for(int i=0;i<COLORS.length;i++){
            final int index=i;
            TextView swatch=s.button(i==selected[0]?"✓":"",COLORS[i],Color.WHITE,v->{
                selected[0]=index;
                for(int k=0;k<colors.getChildCount();k++)((TextView)colors.getChildAt(k)).setText(k==index?"✓":"");
            });
            swatch.setContentDescription(new String[]{"Bleu","Rouge","Vert","Violet","Orange","Ardoise"}[i]);
            s.pad(swatch,0,0);
            colors.addView(swatch,s.share(42));
        }
        AlertDialog d=new AlertDialog.Builder(s).setTitle(old==null?"Nouveau profil":"Modifier le profil")
            .setView(form).setPositiveButton("Enregistrer",null)
            .setNegativeButton("Annuler",(dlg,i)->show(s,launch))
            .setOnCancelListener(dlg->show(s,launch)).show();
        d.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            String n=input.getText().toString().trim();
            if(n.isEmpty()){input.setError("Choisis un nom");return;}
            for(String key:ids.split(",")) if(!key.equals(id)&&name(p,key).equalsIgnoreCase(n)){
                input.setError("Ce nom est déjà utilisé");return;
            }
            SharedPreferences.Editor e=p.edit().putString("name."+id,n).putInt("color."+id,selected[0]);
            if(old==null)e.putString("ids",ids+","+id);
            e.apply();
            d.dismiss();
            s.refreshAvatar();
            show(s,launch);
        });
    }
}
