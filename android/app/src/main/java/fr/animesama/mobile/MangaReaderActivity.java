package fr.animesama.mobile;

import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Matrix;
import android.os.Bundle;
import android.view.*;
import android.widget.*;
import org.json.*;
import java.io.IOException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;

/** A single sampled bitmap keeps page changes affordable on 32-bit tablets. */
public final class MangaReaderActivity extends Screen {
    private static final ExecutorService IMAGES=Executors.newSingleThreadExecutor(
        r->new Thread(null,r,"MangaPage",3<<20));
    private String chapter,title;
    private JSONArray pages;
    private int page,request;
    private Future<?> task;
    private Sheet sheet;
    private TextView previous,next,counter;
    private LinearLayout status;
    private SeekBar seek;

    static JSONArray recent(Screen s){
        try{return new JSONArray(Profiles.progress(s).getString("reading","[]"));}
        catch(JSONException e){return new JSONArray();}
    }
    private void remember(){
        JSONArray old=recent(this), items=new JSONArray();
        try{
            items.put(new JSONObject().put("chapter",chapter).put("title",title).put("page",page));
            for(int i=0;i<old.length() && items.length()<30;i++){
                JSONObject entry=old.optJSONObject(i);
                if(entry!=null && !chapter.equals(entry.optString("chapter")))items.put(entry);
            }
            Profiles.progress(this).edit().putString("reading",items.toString()).apply();
        }catch(JSONException ignored){}
    }
    @Override protected void onCreate(Bundle state){
        super.onCreate(state);
        chapter=getIntent().getStringExtra("chapter");
        title=getIntent().getStringExtra("title");
        if(chapter==null || chapter.isEmpty()){finish();return;}
        JSONArray history=recent(this);
        for(int i=0;i<history.length();i++){
            JSONObject entry=history.optJSONObject(i);
            if(chapter.equals(entry.optString("chapter")))page=entry.optInt("page");
        }
        if(state!=null)page=state.getInt("page",page);
        LinearLayout root=box(false),head=box(true);
        head.addView(button("‹ Retour",BG,ACCENT,v->finish()));
        TextView heading=text(title,16,INK,true);
        lines(heading,2);
        head.addView(heading,share(52));
        root.addView(head);
        FrameLayout stage=new FrameLayout(this);
        stage.setBackgroundColor(0xff101013);
        sheet=new Sheet();
        stage.addView(sheet,MATCH,MATCH);
        status=box(false);
        status.setGravity(Gravity.CENTER);
        status.setBackgroundColor(BG);
        stage.addView(status,MATCH,MATCH);
        root.addView(stage,new LinearLayout.LayoutParams(MATCH,0,1));
        seek=new SeekBar(this);
        seek.setEnabled(false);
        seek.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener(){
            public void onStartTrackingTouch(SeekBar s){}
            public void onProgressChanged(SeekBar s,int i,boolean user){if(user)counter.setText((i+1)+" / "+pages.length());}
            public void onStopTrackingTouch(SeekBar s){show(s.getProgress());}
        });
        root.addView(seek,size(MATCH,36));
        LinearLayout bar=box(true);
        previous=button("‹ Préc.",PANEL,INK,v->show(page-1));
        next=button("Suite ›",ACCENT,ON_ACCENT,v->show(page+1));
        counter=text("…",15,INK,true);
        counter.setGravity(Gravity.CENTER);
        bar.addView(previous,share(48));
        bar.addView(counter,share(48));
        bar.addView(next,share(48));
        pad(bar,8,6);
        root.addView(bar);
        content(root);
        fetch();
    }
    private void fetch(){
        status.setVisibility(View.VISIBLE);
        busy(status);
        previous.setEnabled(false);
        next.setEnabled(false);
        seek.setEnabled(false);
        pages=null;
        load(Api.json("manga_pages","chapter",chapter),(data,error)->{
            pages=data==null?null:data.optJSONArray("pages");
            if(pages==null||pages.length()==0){
                message(status,error==null?"Ce chapitre ne contient aucune page.":error,this::fetch);
                return;
            }
            seek.setMax(pages.length()-1);
            seek.setEnabled(true);
            show(Math.min(Math.max(0,page),pages.length()-1));
        });
    }
    private static Bitmap decode(String url,int width,int height) throws IOException {
        byte[] raw=Api.request(Api.json("artwork","url",url));
        BitmapFactory.Options o=new BitmapFactory.Options();
        o.inJustDecodeBounds=true;
        BitmapFactory.decodeByteArray(raw,0,raw.length,o);
        if(o.outWidth<=0||o.outHeight<=0)throw new IOException();
        o.inSampleSize=1;
        while((long)(o.outWidth/o.inSampleSize)*(o.outHeight/o.inSampleSize)>3600000L ||
                Math.max(o.outWidth,o.outHeight)/o.inSampleSize>4096 ||
                (o.outWidth/o.inSampleSize>width*2 && o.outHeight/o.inSampleSize>height*2))o.inSampleSize*=2;
        o.inJustDecodeBounds=false;
        return BitmapFactory.decodeByteArray(raw,0,raw.length,o);
    }
    private void show(int index){
        if(pages==null||index<0||index>=pages.length())return;
        if(task!=null)task.cancel(false);
        int token=++request;
        page=index;
        counter.setText((index+1)+" / "+pages.length());
        previous.setEnabled(index>0);
        next.setEnabled(index+1<pages.length());
        previous.setAlpha(previous.isEnabled()?1f:0.4f);
        next.setAlpha(next.isEnabled()?1f:0.4f);
        seek.setProgress(index);
        status.setVisibility(View.VISIBLE);
        busy(status);
        sheet.setImageDrawable(null);
        String url=pages.optJSONObject(index).optString("url");
        int w=getResources().getDisplayMetrics().widthPixels,h=getResources().getDisplayMetrics().heightPixels;
        task=IMAGES.submit(()->{
            Bitmap result=null;
            try{result=decode(url,w,h);}catch(IOException|RuntimeException ignored){}
            Bitmap image=result;
            runOnUiThread(()->{
                if(gone()||token!=request)return;
                if(image==null){
                    message(status,"Page indisponible. Recharge le chapitre pour renouveler le lien.",this::fetch);
                    return;
                }
                status.setVisibility(View.GONE);
                sheet.setImageBitmap(image);
                sheet.resetZoom();
                enter(sheet,0);
                remember();
            });
        });
    }
    @Override protected void onSaveInstanceState(Bundle out){
        super.onSaveInstanceState(out);
        out.putInt("page",page);
    }
    @Override protected void onDestroy(){
        request++;
        if(task!=null)task.cancel(false);
        super.onDestroy();
    }
    private final class Sheet extends ImageView{
        private float zoom=1,x,y;
        private final ScaleGestureDetector pinch;
        private final GestureDetector gestures;
        Sheet(){
            super(MangaReaderActivity.this);
            setScaleType(ScaleType.MATRIX);
            setContentDescription("Page du manga. Double toucher pour zoomer.");
            pinch=new ScaleGestureDetector(getContext(),new ScaleGestureDetector.SimpleOnScaleGestureListener(){
                @Override public boolean onScale(ScaleGestureDetector d){
                    scale(zoom*d.getScaleFactor(),d.getFocusX(),d.getFocusY());
                    return true;
                }
            });
            pinch.setQuickScaleEnabled(false);
            gestures=new GestureDetector(getContext(),new GestureDetector.SimpleOnGestureListener(){
                @Override public boolean onDown(MotionEvent e){return true;}
                @Override public boolean onDoubleTap(MotionEvent e){
                    scale(zoom>1?1:2.5f,e.getX(),e.getY());return true;
                }
                @Override public boolean onScroll(MotionEvent a,MotionEvent b,float dx,float dy){
                    if(!pinch.isInProgress() && zoom>1){x-=dx;y-=dy;fit();}return true;
                }
                @Override public boolean onFling(MotionEvent a,MotionEvent b,float vx,float vy){
                    if(a!=null && zoom==1 && Math.abs(vx)>Math.abs(vy) && Math.abs(a.getX()-b.getX())>dp(60)){
                        show(page+(vx<0?1:-1));return true;
                    }
                    return false;
                }
            });
        }
        void resetZoom(){zoom=1;x=y=0;fit();}
        void scale(float target,float fx,float fy){
            float next=Math.min(6,Math.max(1,target));
            float dx=fx-getWidth()/2f,dy=fy-getHeight()/2f;
            x=dx+(x-dx)*next/zoom;y=dy+(y-dy)*next/zoom;
            zoom=next;fit();
        }
        void fit(){
            if(getDrawable()==null||getWidth()==0||getHeight()==0)return;
            float w=getDrawable().getIntrinsicWidth(),h=getDrawable().getIntrinsicHeight();
            float k=Math.min(getWidth()/w,getHeight()/h)*zoom;
            float mx=Math.max(0,(k*w-getWidth())/2),my=Math.max(0,(k*h-getHeight())/2);
            x=Math.max(-mx,Math.min(mx,x));y=Math.max(-my,Math.min(my,y));
            Matrix m=new Matrix();
            m.setScale(k,k);
            m.postTranslate((getWidth()-k*w)/2+x,(getHeight()-k*h)/2+y);
            setImageMatrix(m);
        }
        @Override protected void onSizeChanged(int w,int h,int ow,int oh){super.onSizeChanged(w,h,ow,oh);fit();}
        @Override public boolean onTouchEvent(MotionEvent e){
            pinch.onTouchEvent(e);
            gestures.onTouchEvent(e);
            return true;
        }
    }
}
