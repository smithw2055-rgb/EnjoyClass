// Original vector parts for the 160 x 300 logical-pixel instrument bay.
#include <aero/motion/MotionBinaryCodec.hpp>
#include <fstream>
#include <iostream>
#include <cmath>
#include <algorithm>
#include <initializer_list>
using namespace aero::motion;

struct Instrument {
    MotionDocumentBuilder doc;
    struct ShapeGroup { unsigned node; unsigned first; unsigned end; };
    std::vector<ShapeGroup> shapeGroups;
    static constexpr unsigned steel=0xff86a5be, light=0xffdeeffa, ink=0xff102335,
        cyan=0xff49dfec, gold=0xffffb75b;
    void shape(float x,float y,float w,float h,unsigned color,
               const char* name="",bool round=false,float angle=0) {
        MotionNodeDef node{};
        node.kind=MotionNodeKind::Shape;
        node.name=doc.InternString(name);
        node.x=x; node.y=y; node.rotationRad=angle;
        const auto i=static_cast<unsigned>(doc.nodes.size());
        node.pathsRange={static_cast<unsigned>(doc.paths.size()),1};
        node.paintsRange={static_cast<unsigned>(doc.paints.size()),1};
        MotionPathDef path{};
        path.width=w; path.height=h;
        path.kind=round ? MotionPathKind::Ellipse : MotionPathKind::Rectangle;
        MotionPaintDef paint{};
        paint.style=MotionPaintStyle::Solid;
        paint.solidArgb=color;
        doc.nodes.push_back(node);
        doc.paths.push_back(path);
        doc.paints.push_back(paint);
        doc.u32Indices.push_back(i);
    }
    void disc(float x,float y,float d,unsigned color) {
        shape(x,y,d,d,color,"",true);
    }
    // Gradients are local to the part, so highlights move with the hardware.
    void shade(std::initializer_list<unsigned> colors,bool vertical=false,bool radial=false) {
        auto& p=doc.paints.back();
        const auto& path=doc.paths.back();
        p.style=radial?MotionPaintStyle::RadialGradient:MotionPaintStyle::LinearGradient;
        p.gradX0=vertical?0:-path.width*.5f;
        p.gradX1=-p.gradX0;
        p.gradY0=vertical?-path.height*.5f:0;
        p.gradY1=-p.gradY0;
        if(radial) {
            const bool glow=((*(colors.end()-1)) >> 24)==0;
            p.gradX0=glow ? 0 : -path.width*.16f;
            p.gradY0=glow ? 0 : -path.height*.19f;
            p.gradX1=path.width*(glow ? .5f : .55f);
            p.gradY1=p.gradY0;
        }
        p.stopsRange={static_cast<unsigned>(doc.paintStops.size()),static_cast<unsigned>(colors.size())};
        unsigned i=0;
        for(auto color:colors) doc.paintStops.push_back({float(i++)/(colors.size()-1),color});
    }
    void chrome(float x,float y,float w,float h,bool horizontal=false,const char* name="") {
        shape(x,y,w,h,steel,name);
        doc.paths.back().radiusTL=std::min(w,h)*.23f;
        shade({0xff455868,0xff94acbb,0xfff5fafb,0xffb3c8d2,0xff788f9d,0xff425161,0xff91a6b0},horizontal);
    }
    void screw(float x,float y,float d) {
        disc(x,y,d,ink);
        disc(x,y,d*.82f,steel);
        shade({0xffffffff,0xff8596a3,0xff283749},false,true);
        shape(x,y,d*.56f,1,ink,"",false,-.65f);
    }
    // Face, bevel and contact shadow are separate so broad highlights do not
    // read as outlines. Use the same upper-left light across the whole kit.
    void housing(float x,float y,float w,float h,unsigned face) {
        shape(x+1,y+4,w+4,h+3,0x85030b13);
        doc.paths.back().radiusTL=4;
        shape(x,y,w,h,steel);
        doc.paths.back().radiusTL=4;
        shade({0xffd4e3ea,0xff718a9c,0xff273d4c,0xff526d7e},true);
        shape(x,y,w-5,h-5,face);
        doc.paths.back().radiusTL=2;
        shape(x,y-h*.5f+1.5f,w-9,1.1f,0x83e5f2f8);
    }
    void tire(float x,float y,float d) {
        disc(x,y,d,0xff070e15);
        disc(x,y,d-1.5f,0xff303b44);
        shade({0xff626f79,0xff343e45,0xff0b121b},false,true);
        disc(x,y,d*.74f,ink);
        disc(x,y,d*.65f,steel);
        shade({0xffe8f1f5,0xffbacdd7,0xff4a6174,0xffa2bac8},true);
        disc(x,y,d*.47f,0xff4e677a);
        for(int i=0;i<5;++i) {
            float a=i*1.256637f;
            disc(x+std::cos(a)*d*.16f,y+std::sin(a)*d*.16f,d*.08f,0xff223646);
        }
        screw(x,y,d*.31f);
    }
    void emitter(float x,float y,bool small) {
        const float k=small?.49f:1.f;
        chrome(x,y+18*k,16*k,45*k);
        housing(x,y,64*k,31*k,0xff334a5b);
        chrome(x-4*k,y-3*k,48*k,20*k,true);
        chrome(x+21*k,y-3*k,13*k,25*k);
        disc(x+25*k,y-3*k,14*k,0xff081929);
        spot(x+26*k,y-3*k,11*k,0xff5741u,.9f);
        disc(x+26*k,y-3*k,3.5f*k,0xffffdfb9);
        for(int i=0;i<4;++i) shape(x-17*k+i*4*k,y-3*k,1.0f*k,17*k,0xaa2b3c49);
    }
    void fork(float x,float y,bool active) {
        oval(x,y+46,77,10,0x78030a13);
        shape(x,y+33,70,26,0xffa06033);
        doc.paths.back().radiusTL=3;
        shade({0xffe3a267,0xffb37644,0xff6e3922,0xff9d5e36},true);
        glassContour({vertex(x-34,y+20),vertex(x-26,y+14),vertex(x+30,y+14),
                      vertex(x+35,y+21)},0xffd69758);
        contourGradient(x-30,y+15,x+26,y+22,{0xffa66b40,0xffe8bf86,0xffb47643});
        shape(x-1,y+34,59,16,0xff452417);
        shade({0xff2a180e,0xff482719,0xff814f31},true);
        shape(x+1,y+42,58,2.4f,0xffd1935b);
        for(int i=0;i<8;++i) shape(x-14+i*4,y+16+(i%2)*1.5f,9+i%4*5,.55f,0x58673a20,"",false,.015f);
        screw(x-30,y+34,3);
        chrome(x,y+16,18,6,true);
        chrome(x,y+5,7,21);
        for(int i=-1;i<=1;i+=2) {
            shape(x+i*13,y-6,9,15,steel,"",false,i*.72f);
            shade({0xff526678,light,0xff566979});
            chrome(x+i*14,y-29,8,50,false,i<0?"Left":"Right");
            shape(x+i*14-1,y-29,1,48,0xaaffffff,i<0?"LeftEdge":"RightEdge");
        }
        chrome(x,y-2,22,8,true);
        if(active) { screw(x-25,y+32,4); }
    }
    void cart(float x,float bottom,bool flag=true) {
        oval(x,bottom+1,76,8,0x83030813);
        for(int side:{-1,1}) tire(x+side*24,bottom-14,18);
        // Low lab cart extrusion, with an open accessory tray and visible axles.
        glassContour({vertex(x-37,bottom-27),vertex(x-27,bottom-34),
                      vertex(x+26,bottom-34),vertex(x+36,bottom-27)},0xff9eb6c3);
        contourGradient(x-34,bottom-34,x+30,bottom-27,{0xff6f899a,0xffd4e4eb,0xffa3bccd,0xff5c788b});
        shape(x,bottom-30,49,4,0xff3c5a6c);
        shape(x,bottom-33,40,1.2f,0xff7f9bab);
        shape(x,bottom-22,71,11,0xff334c61);
        doc.paths.back().radiusTL=2;
        shade({0xffd6e5ed,0xff89a0ae,0xff547081,0xff30495a},true);
        shape(x,bottom-19,68,1.1f,0xff233e53);
        if(flag) {
            // Removable photogate flag appears only on the timed bench.
            chrome(x+10,bottom-34,8,3,true);
            shape(x+10,bottom-41,6,14,0xff203445);
            shape(x+7.5f,bottom-41,1,14,0xff94aebc);
        }
        for(int side:{-1,1}) {
            chrome(x+side*37,bottom-23,5,6);
            tire(x+side*22,bottom-11,22);
            screw(x+side*9,bottom-22,3.1f);
        }
    }
    void candle() {
        // Wick and flame register to the object at (40,75).
        oval(40,142,52,8,0x78030a12);
        spot(40,87,55,0xffa64eu,.43f);
        glassContour({vertex(40,73,0,0,5,8),vertex(46,87,0,-6,0,9),
                      vertex(39,98,5,0,-5,0),vertex(34,89,0,5,0,-5)},0xffec842e);
        contourGradient(39,73,39,98,{0x1affb040,0xffef9a40,0xffffe79a,0xff74cbee});
        oval(40,90,7,15,0xeaffdfa3);
        shade({0xfffffff1,0xffffd995,0x00ffad42},false,true);
        shape(40,99,1.5f,10,0xff51331e,"",false,.11f);
        shape(40,117,18,32,0xfffeeac5);
        doc.paths.back().radiusTL=2;
        shade({0xff875e3d,0xffe7c897,0xfffff4cd,0xffe3bb87,0xff9d7346});
        oval(40,102,18,5,0xffbd8b55);
        shade({0xffb88e58,0xfff5dcb1,0xffe9b37e},true);
        glassContour({vertex(33,102),vertex(36,103),vertex(35.5f,119,1,3,-2,3),
                      vertex(33,113)},0xbff5dcb0);
        contourGradient(33,102,38,117,{0x52f1c68e,0xfff8e4be,0x00f3ce9c});
        chrome(40,133,23,10);
        chrome(40,140,42,6,true);
        screw(40,133,6);
    }
    void bench(int chapter) {
        if(chapter==1) fork(40,87,true);
        if(chapter==2) {
            // Front view of the LED module, kept centered at the optical anchor.
            disc(40,80,27,ink);
            disc(40,80,25,steel);
            shade({0xffdceaf0,0xff7792a2,0xff223646,0xffa9bfcb},true);
            disc(40,80,18,ink);
            disc(40,80,13,0xff822c27);
            spot(40,80,31,0xff5448u,.77f);
            disc(40,80,4.5f,0xffffecce);
        }
        if(chapter==3) candle();
        if(chapter==4) thermalRig();
        if(chapter==5) cart(40,80,false);
    }
    void thermometer(float x,float top,bool softGlass=false,float stemExtension=0.f) {
        shape(x,top+58,18,140,steel);
        shade({0xff7698aa,0xffe3f6ff,0xff879ea9,0xffd2e2e9,0xff526c7e});
        shape(x,top+58,10,138,0xfff6efdc);
        // The upper capillary and its scale stay registered; extend only the
        // ungraduated immersion stem so the bulb can sit inside the sample.
        if(stemExtension>0.f) {
            shape(x,top+130+stemExtension*.5f,7.5f,stemExtension+9.f,0xb8bfdbe8);
            shade({0xff718da1,0xffe0f2f7,0xff6d91a3,0xffb4cbd6});
        }
        shape(x,top+64+stemExtension*.5f,stemExtension>0.f?3.8f:5.f,132+stemExtension,0xffbd1f1d);
        shade({0xff81211d,0xffff6046,0xffbc1719});
        for(int i=0;i<=32;++i) shape(x+12,top+i*3.75f,i%4?5:11,1,i%4?steel:light);
        const float bulbY=top+132+stemExtension;
        const float bulbW=stemExtension>0.f?11.f:24.f;
        oval(x,bulbY,bulbW,stemExtension>0.f?15.f:24.f,steel);
        shade({light,0xff86a7bc,0xff44607b},false,true);
        oval(x,bulbY,bulbW*.79f,stemExtension>0.f?11.f:19.f,0xffbb2e29);
        shade({0xffffafa1,0xffed3727,0xff8c131a,0xff591221},false,true);
        if(softGlass) {
            // Off-axis pin light and a tapered glass reflection, not white decals.
            spot(x-bulbW*.16f,bulbY-bulbW*.17f,bulbW*.26f,0xfff1f6u,0.76f);
            glassContour({vertex(x-7.1f,top-6),vertex(x-5.1f,top+11),
                          vertex(x-5.6f,top+94,0,-10,0,8),vertex(x-7,top+111),
                          vertex(x-7.8f,top+90,0,8,0,-9)},0xa1e4f8ff);
            contourGradient(x-7,top-6,x-6,top+111,{0x00e8faff,0xb1e8faff,0x78d7f1ff,0x00d7f1ff});
        } else {
            shape(x-4,top+128,5,2,0xabffffff,"",true,-.6f);
            shape(x-7,top+53,1,122,0xcbffffff);
        }
        shape(x,top-10,18,4,light,"",true);
        for(int i=0;i<12;++i) {
            auto name=std::string("Cover")+std::to_string(i);
            shape(x,top+5,6,10,0xfff6efdc,name.c_str());
        }
        shape(x,top+60,7,2,0xffa62018,"Meniscus");
    }
    // A single board keeps the clamp, scale and bulb registered under uniform scaling.
    void oval(float x,float y,float w,float h,unsigned color) {
        shape(x,y,w,h,color,"",true);
    }
    void fastening(float x,float y) {
        chrome(x,y,32,23,true);
        chrome(x-18,y,9,14);
        for(int i=-2;i<=2;++i) shape(x-18+i*1.6f,y,.8f,12,0xaa192933);
        screw(x+2,y,15);
    }
    void retortStand() {
        // Cast base with recessed rubber feet and two levels of machined edges.
        oval(145,411,276,15,0x78030810);
        for(int x:{38,245}) shape(x,409,30,8,0xff111920);
        shape(139,397,250,24,0xff293947);
        doc.paths.back().radiusTL=6;
        shade({0xff9baeba,0xff596d7c,0xff344451,0xff192837},true);
        shape(139,388,246,16,steel);
        shade({0xff455a68,0xff9daebb,0xff607787},true);
        shape(139,397,246,2,0xc6c3d6de);
        shape(139,401,246,1,0x80657c8b);
        for(int x:{32,248}) screw(x,402,7);
        chrome(44,211,12,346);
        oval(44,38,12,4,light);
        chrome(44,378,26,22);
        chrome(44,367,30,6,true);
        screw(44,379,9);
        chrome(100,62,119,9,true);
        fastening(44,62);
        // The tripod bears the gauze; the upright holds the sample tube.
        chrome(94,116,100,8,true);
        fastening(44,116);
        // Behind the burner: back strut, two splayed steel legs, then the wire platform.
        chrome(158,332,7,104);
        shape(101,334,8,110,0xff52636d,"",false,0.28f);
        shade({0xff203647,0xffa5becb,0xff536b79});
        shape(216,334,8,110,0xff52636d,"",false,-0.28f);
        shade({0xff243747,0xffb7c6cf,0xff5b6f7d});
        oval(87,388,15,5,0xff263541);
        oval(229,388,15,5,0xff263541);
        // A horizontal ring joins the tripod's three legs under the square gauze.
        oval(158,286,151,22,0xff324755);
        oval(158,283,149,20,0xff9bafba);
        oval(158,283,139,15,0xff2e4353);
        glassContour({vertex(88,271),vertex(226,271),vertex(249,289),vertex(67,289)},0xff50606a);
        contourGradient(0,272,0,294,{0xff8b9da3,0xff364650,0xff192b39});
        for(int i=0;i<24;++i) {
            const float q=float(i)/23.f, x=88+138*q, y=67+182*q;
            glassContour({vertex(x,272),vertex(y,289)},0xb1bfd2d8,0.75f,false);
        }
        for(int i=0;i<5;++i) {
            const float t=float(i)/4.f;
            glassContour({vertex(88-21*t,272+17*t),vertex(226+23*t,272+17*t)},0xc1b6cbd3,0.85f,false);
        }
        glassContour({vertex(88,271),vertex(226,271),vertex(249,289),vertex(67,289)},0xffc2d5dd,1.3f);
    }
    void spiritLamp() {
        oval(158,387,120,12,0x88091620);
        oval(158,363,96,54,0x9380a2b5);
        shade({0xcca7bec9,0x4759798b,0x84547388,0x304b677b,0xe7c8e7f4});
        oval(158,371,87,31,0xa25d9eac);
        oval(158,365,87,12,0xabccedef);
        oval(158,366,85,11,0xff6695a4);
        shade({0xff345064,0xffabd7d9,0xff538093,0xffa4c4cd});
        oval(158,384,63,7,0xff9eb5be);
        oval(158,383,59,5,0xff345767);
        glassContour({vertex(118,353,0,0,5,-7),vertex(137,344,-8,1,5,0),
                      vertex(146,347),vertex(130,352,8,-3,-7,3),vertex(120,363)},0x91c0eeff);
        contourGradient(118,363,138,344,{0x00dbf6ff,0xafdbf6ff,0x00effbff});
        spot(121,355,8.f,0xe3f7ffu,0.42f);
        spot(193,362,7.f,0xb8e4f4u,0.35f);
        chrome(158,339,37,15);
        chrome(158,332,44,7,true);
        for(int i=-7;i<=7;++i) shape(158+i*2.4f,340,.8f,7,0x930e2131);
        shape(158,326,8,8,0xff493e38);
        // Separate illumination from the flame silhouette. A single authored
        // parent controls the entire glow; the burner and reflected grid stay put.
        MotionNodeDef halo{};
        halo.kind=MotionNodeKind::Group;
        halo.name=doc.InternString("HeatHalo");
        halo.x=158.f; halo.y=313.f;
        const auto group=static_cast<unsigned>(doc.nodes.size());
        doc.nodes.push_back(halo);
        const auto first=static_cast<unsigned>(doc.nodes.size());
        flameGlow(0,-6,62,72,0xff941du,.23f);
        flameGlow(0,1,36,43,0xffa538u,.29f);
        flameGlow(0,-24,47,14,0xffc071u,.26f);
        // Feather the vector tongue itself; its ambient halo is a separate paint.
        constexpr float spread[]{1.64f,1.53f,1.42f,1.31f,1.21f,1.13f};
        constexpr float coverage[]{.014f,.035f,.066f,.117f,.202f,.34f};
        float previous=0.f;
        for(unsigned i=0;i<6;++i) {
            const float a=(coverage[i]-previous)/(1.f-previous);
            flameTongue(0,1,spread[i],withOpacity(0xff9d39u,a));
            previous=coverage[i];
        }
        const auto end=static_cast<unsigned>(doc.nodes.size());
        for(auto i=first;i<end;++i) doc.nodes[i].parentNodeIdx=group;
        shapeGroups.push_back({group,first,end});

        // A curved tongue with a warm outer envelope and cooler base.
        flameTongue(0,0,1.f,0xffffa244);
        doc.nodes.back().name=doc.InternString("Flame");
        doc.nodes.back().x=158.f; doc.nodes.back().y=312.f;
        contourGradient(0,-23,0,14,{0x2fff8a32,0xa8ff9232,0xe7ffbd62,0xd6ff7f34,0xa94793cb});
        glassContour({vertex(-1,-14,0,0,4,5),vertex(5,0,0,-4,0,6),
                      vertex(0,9,4,0,-4,0),vertex(-5,1,0,4,0,-4)},0xfffff8ceu);
        doc.nodes.back().name=doc.InternString("WickGlow");
        doc.nodes.back().x=158.f; doc.nodes.back().y=317.f;
        contourGradient(0,-14,0,9,{0x00fff7b5,0xc5fff1a8,0xfffff5b9,0xf8fff1c1,0xb9a5d9ff});
    }
    static unsigned withOpacity(unsigned rgb,float opacity) {
        return (static_cast<unsigned>(std::lround(std::clamp(opacity,0.f,1.f)*255.f))<<24u)|
            (rgb&0x00ffffffu);
    }
    void flameTongue(float x,float y,float scale,unsigned color) {
        const auto at=[&](float px,float py,float ix,float iy,float ox,float oy) {
            return vertex(x+px*scale,y+py*scale,ix*scale,iy*scale,ox*scale,oy*scale);
        };
        glassContour({at(-2,-23,0,0,8,10),at(10,0,0,-10,0,9),at(0,14,7,0,-7,0),
                      at(-10,3,0,8,-1,-9),at(-6,-12,-1,5,2,4),at(-6,-5,0,-1,1,-5)},color);
    }
    // Nested vector iso-opacity contours approximate a soft anisotropic halo.
    // Alpha increments account for over-composition. No bitmap or blur pass.
    void flameGlow(float x,float y,float w,float h,unsigned rgb,float peak) {
        constexpr int steps=12;
        float previous=0.f;
        for(int i=steps;i>0;--i) {
            const float t=float(i)/steps;
            const float target=peak*(std::exp(-3.4f*t*t)-std::exp(-3.4f))/(1.f-std::exp(-3.4f));
            const float ink=(target-previous)/(1.f-previous);
            if(ink*255.f<0.7f) continue;
            const auto color=withOpacity(rgb,ink);
            if((color>>24u)==0u) continue;
            shape(x,y,w*t,h*t,color,"",true);
            previous+=(1.f-previous)*float(color>>24u)/255.f;
        }
        // The innermost cap fills the residual center without a bright disk.
        const auto last=withOpacity(rgb,(peak-previous)/(1.f-previous));
        if((last>>24u)!=0u) shape(x,y,w/steps,h/steps,last,"",true);
    }
    void spot(float x,float y,float size,unsigned rgb,float peak,const char* name="",float tilt=0.f) {
        shape(x,y,size,size,withOpacity(rgb,peak),name,true,tilt);
        shade({withOpacity(rgb,peak),withOpacity(rgb,peak*.36f),withOpacity(rgb,peak*.065f),
               withOpacity(rgb,0.f)},false,true);
    }
    static MotionPathVertexDef vertex(float x, float y, float inX=0, float inY=0,
                                      float outX=0, float outY=0) {
        MotionPathVertexDef v{};
        v.x=x; v.y=y; v.inX=inX; v.inY=inY; v.outX=outX; v.outY=outY;
        v.vertexFlags=4u; // independent cubic handles
        return v;
    }
    void glassContour(std::initializer_list<MotionPathVertexDef> points, unsigned argb,
                      float stroke=0, bool closed=true) {
        shape(0,0,1,1,argb);
        auto& path=doc.paths.back();
        path.kind=MotionPathKind::Points;
        path.closed=closed ? 1u : 0u;
        path.verticesRange={static_cast<unsigned>(doc.pathVertices.size()),static_cast<unsigned>(points.size())};
        doc.pathVertices.insert(doc.pathVertices.end(),points.begin(),points.end());
        if(stroke>0) {
            auto& paint=doc.paints.back();
            paint.isStroke=1u;
            paint.strokeThickness=stroke;
        }
    }
    void contourGradient(float x0,float y0,float x1,float y1,std::initializer_list<unsigned> colors) {
        auto& paint=doc.paints.back();
        paint.style=MotionPaintStyle::LinearGradient;
        paint.gradX0=x0; paint.gradY0=y0; paint.gradX1=x1; paint.gradY1=y1;
        paint.stopsRange={static_cast<unsigned>(doc.paintStops.size()),static_cast<unsigned>(colors.size())};
        unsigned i=0;
        for(auto c:colors) doc.paintStops.push_back({float(i++)/float(colors.size()-1),c});
    }
    void reflectionRibbon(float topX,float middleX,float bottomX,float y0,float y1,
                          float width,unsigned rgb,float strength) {
        constexpr int levels=8;
        float accumulated=0.f;
        for(int i=levels;i>0;--i) {
            const float t=float(i)/levels;
            const float ym=y0+(y1-y0)*.47f;
            const float half=width*.5f*t;
            const float destination=strength*(1.f-t*t);
            const float layer=(destination-accumulated)/(1.f-accumulated);
            const auto a=withOpacity(rgb,layer);
            if((a>>24u)==0u) continue;
            const float span=(y1-y0);
            glassContour({vertex(topX,y0,0,0,4.f*t,.17f*span),
                          vertex(middleX+half,ym,0,-.12f*span,0,.17f*span),
                          vertex(bottomX,y1,3.f*t,-.15f*span,-2.f*t,-.13f*span),
                          vertex(middleX-half,ym,0,.17f*span,0,-.13f*span)},a);
            contourGradient(topX,y0,bottomX,y1,{withOpacity(rgb,0.f),a,a,
                withOpacity(rgb,layer*.58f),withOpacity(rgb,0.f)});
            accumulated+=(1.f-accumulated)*float(a>>24u)/255.f;
        }
    }
    void thermalRig() {
        retortStand();
        spiritLamp();
        // Deep bath, lit from the upper left; the cyan is transmitted light, not an opaque fill.
        oval(158,140,151,31,0xff243849);
        shade({0xff96b9cb,0xff35556d,0xff142e44},true);
        oval(158,140,144,25,0xff384f61);
        shade({0xff4c6f82,0xff253f54,0xff142b40},true);
        glassContour({vertex(83,141),vertex(233,141),vertex(224,259,0,-10,0,12),
                      vertex(193,278,14,0),vertex(124,278,0,0,-14,0),vertex(92,259,0,12,0,-8)},0x354e89a6);
        contourGradient(84,0,233,0,{0x8aa5d6ec,0x4b548ba6,0x243e6783,0x525787a0,0x89a7c9da});
        glassContour({vertex(88,181,-4,0,30,10),vertex(228,181,-30,10,0,0),
                      vertex(220,256,0,-8,0,9),vertex(158,273,33,0,-33,0),
                      vertex(96,256,0,10,0,-9)},0x925cacce);
        contourGradient(99,179,211,275,{0xd79fd6eb,0xc060a8ce,0xbe346d97,0xe1274b6d});
        oval(158,179,139,23,0xbfa5d9ed);
        shade({0xc4a9ddec,0xd774b5d2,0xc0467e9b},true);
        oval(158,180,131,17,0x9874b4d0);
        shade({0xa0b5ecf7,0x60609fc2,0xb6346f97},true);
        oval(158,258,124,20,0x40398bad);
        shade({0x3591d3f2,0x9c193a5c,0x5e367398},true);
        oval(158,264,113,10,0x5d8ad1ee);
        shade({0xbd87cce3,0x184781a3,0x48a2d9e9});
        glassContour({vertex(87,179,0,0,28,16),vertex(227,179,-28,16)},0xbbd9f6ff,1.6f,false);
        // Inner sample tube, immersed in the bath, with a rounded bottom.
        auto tube= {vertex(137,100),vertex(179,100),vertex(177,235,0,-9,0,15),
                     vertex(158,260,11,0,-11,0),vertex(139,235,0,15,0,-9)};
        glassContour(tube,0x5868a8c7);
        contourGradient(137,0,180,0,{0x90accfdf,0x29436786,0x4d5e93af,0xb4bfe5f0});
        glassContour(tube,0xb6b5dced,1.5f);
        oval(158,100,43,12,0xff8db3c5);
        oval(158,100,37,7,0xff355366);
        oval(158,224,36,8,0x7ca5e2f1);
        glassContour({vertex(141,224),vertex(175,224),vertex(172,239,0,-5,0,9),
                      vertex(158,256,8,0,-8,0),vertex(144,239,0,9,0,-5)},0x5775b9d6);
        thermometer(158,80,true,30.f);
        for(int i=0;i<6;++i) {
            auto name="Crystal"+std::to_string(i);
            shape(-500,236,11,10,0x99d5efff,name.c_str(),false,i%2 ? .35f : -.42f);
            doc.paths.back().radiusTL=2;
            shade({0xffeffbff,0xd4badfeb,0xa05f94b5,0xab94c3cf},true);
            spot(-500,229,6.f,0xe5fcffu,.49f,(name+"Glint").c_str());
        }
        glassContour({vertex(140,108),vertex(142,228,0,-14,0,14),
                      vertex(158,255,-8,0,8,0),vertex(174,228,0,13,0,-12),
                      vertex(176,108)},0x91e0f6ff,1.1f,false);
        reflectionRibbon(142,142.8f,150,115,247,4.5f,0xddf7ffu,.31f);
        // Separate rubber-lined jaws: the upper one grips the stem; the
        // lower one supports the test tube above the beaker lip.
        chrome(142,71,24,8,true);
        chrome(156,71,22,11,true);
        shape(158,72,12,4,0xff26333b);
        chrome(157,76,22,5,true);
        screw(143,70,6);
        chrome(138,113,16,7,true);
        chrome(137,115,7,13);
        chrome(176,115,7,13);
        glassContour({vertex(137,115,0,0,6,6),vertex(158,121,-10,0,10,0),
                      vertex(176,115,-6,6)},0xffa2b8c3,4.2f,false);
        glassContour({vertex(139,114,0,0,6,5),vertex(158,119,-9,0,9,0),
                      vertex(174,114,-6,5)},0xff293e4b,2.0f,false);
        // One continuous cubic lip, not a chain of separate dabs.
        glassContour({vertex(83,140,0,0,3,12),vertex(159,154,-43,0,33,0),
                      vertex(218,145,-15,5,8,-3),vertex(240,136,-9,2)},0xe2d0eaf2,2.2f,false);
        glassContour({vertex(83,140,0,0,0,-18),vertex(158,125,-42,0,36,0),
                      vertex(233,138,-15,-9),vertex(240,136)},0xaec0dce9,1.55f,false);
        // Keep a restrained silhouette; let the tapered reflections describe
        // the curve of the wall without doubled white rails.
        glassContour({vertex(85,146),vertex(92,257,-1,-7,2,10),
                      vertex(158,276,-33,0,33,0),vertex(224,257,-2,10,1,-7),
                      vertex(231,151)},0x78c4e6f3,1.12f,false);
        reflectionRibbon(101,105.5f,117,150,267,16.f,0xdbf3ffu,.58f);
        reflectionRibbon(222,218,210,151,254,8.f,0xbce8fau,.32f);
        glassContour({vertex(103,269,0,0,9,5),vertex(123,278,-9,0),
                      vertex(192,278,0,0,9,0),vertex(212,270,-9,5)},0xa7b5e5f4,1.45f,false);
        for(int i=0;i<7;++i) {
            const float y=161+15.f*i;
            shape(216-(i%2?2.f:5.f),y,i%2?6.f:12.f,1.15f,0x89e2f5fb);
        }
    }
    void build(int chapter) {
        if(chapter>5 && chapter<=10) {
            bench(chapter-5);
            if(chapter==9) finish(280,420);
            else finish(80,160);
            return;
        }
        shape(80,150,156,296,0xff102030);
        chrome(29,150,6,252);
        for(int y:{21,279}) screw(29,y,9);
        if(chapter==1) fork(118,158,false);
        if(chapter==2) {
            chrome(117,183,74,12,true);
            chrome(117,170,8,22);
            disc(117,132,72,steel);
            shade({light,0xff53616c,0xffb0c3cd},true);
            disc(117,132,66,ink);
            disc(117,132,61,0xff344854);
            shade({0xff8bceec,0xff365c76,0xff19293a},false,true);
            for(int i=-9;i<=9;++i) {
                float a=i*0.174532925f;
                shape(117+27*std::sin(a),132-27*std::cos(a),1,i%3?4:8,light,"",false,a);
            }
            shape(117,133,64,4,light);
            for(int s:{-1,1}) shape(117+s*10,121,2,28,s==1?gold:0xffff6863,"",false,-s*.785398f);
            screw(117,135,6);
        }
        if(chapter==3) {
            chrome(118,207,72,8,true);
            chrome(118,184,8,38);
            chrome(118,201,34,14,true);
            screw(118,201,8);
            shape(118,129,50,92,steel,"",true);
            shade({light,0xff536f83,0xff15293a,0xffacbecd});
            shape(118,129,43,85,ink,"",true);
            shape(118,129,40,82,cyan,"",true);
            shade({0xffb5e8f9,0xff4687a6,0xff19384f,0xff8ecbdd});
            shape(109,114,5,35,0xbaffffff,"",true,.25f);
            shape(130,144,2,23,0x86ffffff,"",true,.2f);
        }
        if(chapter==4) thermometer(116,80,true);
        if(chapter==5) {
            chrome(117,177,74,12,true);
            for(int i=0;i<15;++i) shape(82+5*i,179,1,i%5?4:8,ink);
            cart(117,171,false);
        }
        // Grade 8 Spring instruments (lab11..lab15)
        if(chapter==11) {
            // Ch6: Equal-arm balance
            chrome(117,196,80,10,true);
            chrome(117,156,8,74);
            chrome(117,122,82,6,true);
            for(int s:{-1,1}) {
                shape(117+s*34,148,1,46,light);
                chrome(117+s*34,170,26,6,true);
            }
            disc(117,122,12,gold);
        }
        if(chapter==12) {
            // Ch7: Spring dynamometer
            chrome(117,146,28,118);
            for(int i=0;i<10;++i) shape(109,102+i*9,8,1.5f,i%2?light:cyan);
            shape(122,146,16,3,gold);
            shape(117,212,6,18,steel);
        }
        if(chapter==13) {
            // Ch8: Galileo frictionless track & cart
            chrome(117,178,84,10,true);
            for(int i=0;i<12;++i) shape(80+i*6.5f,174,1,i%3?4:8,cyan);
            cart(112,169,false);
        }
        if(chapter==14) {
            // Ch9: U-tube manometer
            shape(103,146,12,96,steel);
            shape(131,146,12,96,steel);
            shape(117,190,40,12,steel);
            shape(103,164,6,54,cyan);
            shape(131,142,6,94,cyan);
            shape(117,190,32,6,cyan);
        }
        if(chapter==15) {
            // Ch10: Electroscope
            chrome(117,96,26,26);
            disc(117,96,26,gold);
            chrome(117,146,6,80);
            shape(107,192,3,36,gold,"",false,-0.35f);
            shape(127,192,3,36,gold,"",false,0.35f);
            disc(117,168,52,0x3349dfec);
        }
        chrome(34,150,18,14,true,"Carriage");
        shape(43,150,36,2,gold,"Index");
        finish(160,300);
    }
    void finish(float width,float height) {
        MotionArtboardDef board{};
        board.name=doc.InternString("Lab");
        board.width=width; board.height=height;
        board.nodesRange={0u,static_cast<unsigned>(doc.nodes.size())};
        board.renderOrderRange={0u,static_cast<unsigned>(doc.u32Indices.size())};
        for(const auto& group:shapeGroups) {
            auto& n=doc.nodes[group.node];
            n.childrenRange={static_cast<unsigned>(doc.u32Indices.size()),group.end-group.first};
            for(auto i=group.first;i<group.end;++i) doc.u32Indices.push_back(i);
        }
        doc.artboards.push_back(board);
    }
};

#include "experiment_boards.hpp"

int main(int argc,char** argv) {
    if(argc!=2) return 1;
    for(int i:{1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,100,102,103,104,108,109,111,112,113,116,117,118,119,121}) {
        ExperimentBoard part;
        if(i<100) part.build(i);
        else part.make(i);
        std::vector<std::uint8_t> bytes;
        std::string error;
        if(!part.doc.BuildAmobBytes(bytes,&error)) { std::cerr<<error; return 2; }
        std::ofstream file(std::string(argv[1])+"/lab"+std::to_string(i)+".amob",std::ios::binary);
        if(!file.write(reinterpret_cast<const char*>(bytes.data()),bytes.size())) return 3;
    }
}
