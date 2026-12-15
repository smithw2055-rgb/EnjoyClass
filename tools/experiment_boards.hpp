#pragma once

// MotionView and the drawing / hit layer share an 800 x 480 DIP board.
// A sliding assembly has one parent so chrome, shadows and fasteners stay registered.
struct ExperimentBoard : Instrument {
    static constexpr unsigned dark=0xff1b2d40, rim=0xff41576b;
    void panel(float x,float y,float w,float h) {
        housing(x,y,w,h,dark);
        shade({0xff3d5463,0xff233748,0xff172737},true);
        shape(x,y+h*.5f-6,w-16,1,0x54243948);
        for(int i:{-1,1}) for(int j:{-1,1})
            screw(x+i*(w/2-10),y+j*(h/2-10),7);
    }
    void rail(float x,float y,float w) {
        oval(x,y+16,w+14,13,0x63030913);
        shape(x,y+6,w,20,0xff394e60);
        doc.paths.back().radiusTL=3;
        shade({0xffcbdce3,0xff8299a9,0xff42576a,0xff223749},true);
        shape(x,y-4,w-4,7,steel);
        shade({0xff728b99,0xffc5d5dd,0xff536b7d},true);
        shape(x,y+2,w-10,2,ink);
        shape(x,y+8,w-15,1.1f,0xaaafc7d2);
        for(int s:{-1,1}) { chrome(x+s*(w/2-16),y+10,27,9,true); screw(x+s*(w/2-16),y+11,5); }
    }
    template<class Parts> void movable(const char* name,Parts parts) {
        auto root=static_cast<unsigned>(doc.nodes.size());
        shape(0,0,0,0,0,name);
        auto& group=doc.nodes.back();
        group.kind=MotionNodeKind::Group;
        group.pathsRange={}; group.paintsRange={};
        parts();
        for(auto j=root+1;j<doc.nodes.size();++j) doc.nodes[j].parentNodeIdx=root;
        // The render order array lists the local node indices in creation order.
        doc.nodes[root].childrenRange={root+1,static_cast<unsigned>(doc.nodes.size())-root-1};
    }
    void socket(float x,float y) {
        disc(x,y,26,ink);
        disc(x,y,22,steel);
        shade({light,steel,0xff425568},true);
        disc(x,y,15,ink);
        disc(x,y,8,gold);
        shade({0xffffdf95,0xffb47834,0xff422613},false,true);
    }
    void soundProof() {
        // These are two independent apparatus, never one serial transmission path.
        movable("ForkRig",[&]{
            rail(325,262,427);
            chrome(239,152,8,208);
            chrome(239,253,46,13,true);
            screw(239,253,7);
            fastening(239,59);
            chrome(319,58,160,8,true);
            chrome(399,59,10,12);
            fork(375,212,true);
        });
        movable("BellRig",[&]{
            rail(335,262,420);
            oval(334,234,256,21,0xc60c1721);
            chrome(334,235,262,14,true);
            oval(334,226,234,27,0xff2b3e4c);
            const auto dome={vertex(224,222),vertex(224,126,0,0,0,-48),
                vertex(334,63,-65,0,65,0),vertex(444,126,0,-48),vertex(444,222)};
            glassContour(dome,0x285aabc5);
            chrome(329,193,58,48,true);
            oval(334,142,69,68,0xffa6b8bf);
            shade({0xfff2eff1,0xffb4c2ca,0xff4c6980,0xff95acba},false,true);
            screw(334,140,12);
            glassContour({vertex(345,194),vertex(373,162)},0xffd5a368,3.6f,false);
            disc(373,162,7,0xffd6bd9e);
            glassContour(dome,0x83d5f1fa,1.6f);
            oval(245,147,13,95,0x67d5f9ff);
            shade({0x00d5f6fa,0xa1d5f6fa,0x00d5f6fa},true);
            oval(334,223,216,18,0xff354a59);
            chrome(334,57,30,15,true);
            chrome(474,230,64,8,true);
            chrome(509,228,16,22,true);
            chrome(511,215,26,5,true);
        });
        panel(662,158,216,168);
        shape(662,155,189,102,0xff102431);
        shade({0xff273d4a,0xff10232d},true);
        for(int x:{572,750}) screw(x,226,7);
    }
    void acoustics(bool scope) {
        panel(106,151,122,188);
        for(int y:{100,189}) {
            float d=y==100?50:94;
            disc(106,y,d,ink);
            disc(106,y,d-6,rim);
            shade({0xff15222d,0xff758393,0xff192432},false,true);
            disc(106,y,d-17,dark);
            shade({0xff060e16,0xff1a2837,0xff536474,0xff162231},false,true);
            disc(106,y,d*.61f,0xff283c48);
            shade({0xff718795,0xff293d49,0xff121f29},false,true);
            disc(106,y,d*.30f,steel);
            shade({light,steel,ink},false,true);
        }
        if(scope) {
            panel(485,151,538,226);
            housing(458,148,432,187,0xff081621);
            shape(458,148,426,181,0xff091727);
            shade({0xff172c3a,0xff081824,0xff07121b},true);
            for(int j=0;j<6;++j) shape(747,114+12*j,22,1.2f,0xff152836);
            for(int y:{93,159,223}) socket(707,y);
            movable("Slide",[&]{chrome(0,0,4,18);});
        } else {
            rail(446,256,586);
            movable("Slide",[&]{
                chrome(0,-37,8,68);
                chrome(0,-6,47,14,true);
                panel(0,-93,66,76);
                shape(0,-101,46,24,0xff86c2b5);
                shade({0xffa0d2c7,0xff548981,0xff244848},true);
                oval(0,-168,26,18,0xff344f5a);
                screw(0,-75,11);
                chrome(0,-147,10,34);
                disc(0,-169,36,0xff273846);
                shade({0xff717a7b,0xff323d47,0xff10171f},false,true);
            });
        }
    }
    void colorBox() {
        panel(110,150,132,211);
        for(int i=0;i<3;++i) {
            float y=90+60*i;
            housing(163,y,92,41,0xff30495d);
            chrome(162,y,80,28,true);
            chrome(201,y,13,37);
            oval(209,y,12,27,i==0?0xffa2242b:i==1?0xff23844e:0xff294eaa);
            const auto lamp=i==0?0xff5948u:i==1?0x59fa89u:0x639cffu;
            spot(212,y,27,lamp,.60f);
            oval(210,y,4,17,0xc9e2fbff);
            socket(78,y);
        }
        panel(613,147,275,211);
        for(int x:{553,674}) {
            housing(x,150,103,137,0xff243043);
            shape(x,150,91,124,0xff121e2a);
            shade({0xff6d7781,0xff283644,0xff0e1a27},true);
            chrome(x,84,101,6,true);
        }
        movable("Slide",[&]{chrome(0,0,8,28);screw(0,0,6);});
        rail(344,257,214);
    }
    void refraction() {
        // Circular goniometer with a horizontal transparent cell.
        disc(400,151,265,steel);
        shade({light,0xff566774,0xff25394e,steel},true);
        disc(400,151,254,0xff17293c);
        for(int i=-180;i<180;++i) {
            float a=i*.01745329252f;
            float len=i%10==0?12:(i%5==0?8:4);
            shape(400+(124-len/2)*std::sin(a),151-(124-len/2)*std::cos(a),
                  i%5==0?1.4f:.8f,len,i%5==0?light:0xff779bad,"",false,a);
        }
        glassContour({vertex(292,151,0,0,0,60),vertex(400,259,-60,0,60,0),
                      vertex(508,151,0,60,0,0)},0x753d97c9);
        contourGradient(303,158,486,257,{0x999bdeec,0x523e87b8,0xa634648b,0xb278bed4});
        glassContour({vertex(292,151,0,0,0,60),vertex(400,259,-60,0,60,0),
                      vertex(508,151,0,60,0,0)},0xafcceaf5,1.6f,false);
        chrome(400,151,219,2,true);
        movable("Slide",[&]{
            disc(0,0,24,steel);
            shade({light,steel,ink},false,true);
            disc(0,0,18,ink);
            disc(0,0,11,0xfffb5e39);
            disc(0,0,5,0xffffedbf);
        });
    }
    void lens(bool eye) {
        rail(400,269,705);
        float x=eye?310:350;
        chrome(x,235,9,58);
        chrome(x,259,55,18,true);
        screw(x,259,10);
        panel(92,138,90,146);
        for(int y:{98,138,178}) {
            emitter(134,y,true);
            chrome(115,y,16,12,true);
        }
        if(!eye) {
            chrome(x,215,24,10,true);
            const auto convex=doc.nodes.size();
            movable("ConvexGlass",[&]{
                oval(0,0,30,147,0x7f83bdd9);
                shade({0xa5e3f8ff,0x884b8cab,0x435ba6d0,0xb4b3edf9});
                oval(-4,-9,6,115,0x92c9f8ff);
                shade({0x00d8f3ff,0x96d8f3ff,0x00d8f3ff},true);
            });
            doc.nodes[convex].x=x;
            doc.nodes[convex].y=138.f;
            const auto concave=doc.nodes.size();
            movable("ConcaveGlass",[&]{
                auto contour={vertex(-19,-70),vertex(19,-70,0,0,-12,23),
                    vertex(6,0,0,-27,0,27),vertex(19,70,-12,-23),
                    vertex(-19,70,0,0,12,-23),vertex(-6,0,0,27,0,-27),
                    vertex(-19,-70,12,23)};
                glassContour(contour,0x7f83bdd9);
                contourGradient(-19,-27,19,23,{0xaae3f9ff,0x585382a3,0x497abdce,0xb6b0e5f8});
                glassContour(contour,0x9ec2e9f8,1.3f);
            });
            doc.nodes[concave].x=-1200.f;
        }
        if(eye) {
            oval(475,138,274,220,0xffbac9cc);
            shade({0xffeeefdf,0xff89a9b0,0xff526372,0xffe6d6b9});
            oval(475,138,260,207,0xff7d422b);
            oval(470,138,250,201,0xff172f43);
            shade({0xff224861,0xff112437,0xff1b3345});
            oval(349,138,42,135,0xff739ea9);
            oval(349,138,33,130,0xff13354c);
            oval(370,138,27,120,cyan);
            shade({0xff50869e,0xffd5f5fb,0xff487282});
            chrome(603,138,5,60);
        }
        movable("Slide",[&]{
            chrome(0,-14,28,15,true);
            shape(0,-18,2,32,gold);
        });
    }
    void spectrum() {
        panel(400,170,738,180);
        rail(400,230,674);
        shape(400,160,600,54,0xff0e1b28);
        shape(400,160,600,49,0xff101e2d);
        auto& spectrumPaint=doc.paints.back();
        spectrumPaint.style=MotionPaintStyle::LinearGradient;
        spectrumPaint.gradX0=-300;
        spectrumPaint.gradX1=300;
        const std::pair<int,unsigned> stops[]={{300,0xff101e2d},{379,0xff101e2d},{380,0xff3e1688},
            {430,0xff773ce2},{470,0xff3465df},{496,0xff31c5f0},{526,0xff45dba1},{557,0xff83d971},
            {580,0xffebdf62},{608,0xffef964a},{655,0xffe35945},{725,0xff8f2834},
            {779,0xff431d2c},{780,0xff101e2d},{900,0xff101e2d}};
        spectrumPaint.stopsRange={static_cast<unsigned>(doc.paintStops.size()),sizeof(stops)/sizeof(stops[0])};
        for(const auto& stop:stops) doc.paintStops.push_back({float(stop.first-300)/600.f,stop.second});
        shape(400,137,600,2,0xa4d1e5eb);
        shape(400,184,600,2,0xdd111c29);
        movable("Slide",[&]{
            chrome(0,-6,38,17,true);
            chrome(0,-25,12,30);
            chrome(0,-41,24,10,true);
            shape(0,-57,2,24,light);
            screw(0,-5,8);
        });
    }
    void vessel(bool cold) {
        rail(245,265,360);
        chrome(93,151,12,211);
        fastening(93,75);
        chrome(162,75,128,9,true);
        oval(245,258,243,16,0x81050b13);
        oval(245,114,236,29,0xff345469);
        shade({0xff789faf,0xd031526b,0xd01a3144},true);
        glassContour({vertex(127,114),vertex(363,114),vertex(356,240,0,-18,0,12),
                      vertex(245,263,64,0,-64,0),vertex(134,240,0,12,0,-18)},0x6487c3dd);
        contourGradient(127,0,363,0,{0xb3b2dbea,0x634a839c,0x261c648b,0x526d9eb5,0x8fb8e8f8});
        glassContour({vertex(132,157,0,0,35,13),vertex(358,157,-35,13),
                      vertex(351,239,0,-15,0,9),vertex(245,255,57,0,-57,0),
                      vertex(139,239,0,12,0,-14)},0xa54a99be);
        contourGradient(143,154,328,260,{0xbcb2e0f1,0xaa6caac8,0xad387295,0xb3326386});
        oval(245,156,226,23,0xb697d4ed);
        shade({0xdfb3e1f0,0xad649ab5,0x8b4485ab},true);
        glassContour({vertex(127,114,0,0,8,10),vertex(245,130,-57,0,57,0),
                      vertex(363,114,-8,10)},0xb8d9f0f7,1.7f,false);
        glassContour({vertex(127,114),vertex(134,240,0,-12,0,12),vertex(245,263,-64,0,64,0),
                      vertex(356,240,0,12,0,-12),vertex(363,114)},0x9ebdddeb,1.45f,false);
        reflectionRibbon(146,150,163,125,248,17.f,0xe2f7ffu,.55f);
        for(int i=0;i<=16;++i) shape(335,134+i*7,i%4?9:22,1,0xc8d3eaf4);
        if(cold) {
            chrome(245,88,33,70);
            chrome(245,124,130,15,true);
            movable("Slide",[&]{chrome(0,0,12,19);});
        } else {
            movable("Probe",[&]{
                thermometer(0,-132,true);
                chrome(0,-142,34,10,true);
            });
        }
        panel(591,155,268,166);
        shape(591,154,230,112,0xff0c1e2e);
        for(int x:{506,678}) screw(x,222,9);
    }
    void climate() {
        panel(267,150,440,246);
        shape(267,145,408,194,ink);
        shade({0xff162539,0xff2c607d,0xff7ca6b0},true);
        shape(267,232,408,24,0xff326d97);
        shade({0xff5dbbce,0xff184877},true);
        for(int i=0;i<4;++i) oval(135+i*23,235+i%2*4,34,2,0x98b7e4ec);
        disc(119,90,46,gold);
        shade({0xfffff7ca,0xfffed268,0xffe98b35},false,true);
        movable("Slide",[&]{
            disc(0,0,26,0xffe9edf6);
            shade({light,0xffbde4f3,0xff296684},false,true);
            chrome(0,17,8,10);
        });
        panel(630,149,214,173);
        shape(630,148,180,127,0xff0b1b2b);
    }
    void measure() {
        panel(400,151,742,207);
        shape(400,190,704,94,0xff645242);
        shape(400,184,704,94,steel);
        shade({0xffb8ac88,0xffe2dbb7,0xfff5ead3,0xffdbcca8,0xffb39b76},true);
        shape(400,138,700,1.3f,0xa6fffcdf);
        for(int x:{65,735}) screw(x,212,10);
        movable("Slide",[&]{chrome(0,0,9,54);shape(0,30,2,14,gold);});
        movable("End",[&]{chrome(0,0,9,54);shape(0,30,2,14,gold);});
    }
    void speed() {
        rail(400,201,722);
        // Fork gate: source/receiver face the clear opening at the height of
        // the cart's interruption flag. Bracket stays on the far track edge.
        for(int x:{80,400,720}) {
            chrome(x+9,165,6,60);
            chrome(x-11,147,6,24);
            chrome(x-1,134,27,8,true);
            chrome(x+9,193,28,10,true);
            screw(x+9,192,5);
            shape(x-7,153,3,7,0xff472a26);
            shape(x+5,153,3,7,0xff233441);
            glassContour({vertex(x-5,153),vertex(x+4,153)},0x74f0785e,1,false);
        }
        for(int x:{238,561}) panel(x,73,164,59);
        movable("Slide",[&]{ cart(0,0); });
    }
    void train(float dy,const char* name,unsigned stripe) {
        rail(400,dy,740);
        movable(name,[&]{
            oval(1,-1,117,10,0x84070f18);
            housing(0,-28,112,42,0xff72899b);
            shade({0xffd4e2eb,0xff9aafbb,0xff516d82},true);
            chrome(0,-50,111,9,true);
            shape(0,-17,109,6,stripe);
            shape(0,-21,105,1.1f,0x9ce2f5fb);
            for(int i=-2;i<=2;++i) {
                shape(21*i,-34,16,17,ink);
                shade({0xffb1dbe4,0xff4e788c,0xff1a2e44,0xff324d65},true);
                shape(21*i,-39,12,1,0xabd6f2f8);
            }
            for(int x:{-35,35}) tire(x,-7,14);
            shape(0,-6,2,12,gold);
        });
    }
    void make(int id) {
        shape(400,240,800,480,ink);
        shade({0xff132739,0xff0d1929},true);
        for(int i=0;i<20;++i) shape(20+40*i,150,1,300,0x272e657a);
        for(int j=0;j<8;++j) shape(400,15+38*j,800,1,0x272e657a);
        switch(id) {
            case 100: soundProof(); break;
            case 102: acoustics(false); break;
            case 103: acoustics(true); break;
            case 104: colorBox(); break;
            case 108: refraction(); break;
            case 109: lens(false); break;
            case 111: lens(true); break;
            case 112: spectrum(); break;
            case 113: vessel(false); break;
            case 116: vessel(true); break;
            case 117: climate(); break;
            case 118: measure(); break;
            case 119: speed(); break;
            case 121: train(120,"TrainA",0xff239bb7); train(236,"TrainB",gold); break;
        }
        for(int y:{350,430}) {
            panel(400,y+3,778,74);
            shape(400,y,644,6,ink);
            shape(400,y-2,642,1,steel);
            chrome(400,y,19,24,false,y==350?"HandleA":"HandleB");
            shape(400,y,2,28,y==350?cyan:gold,y==350?"IndexA":"IndexB");
        }
        finish(800,480);
    }
};
