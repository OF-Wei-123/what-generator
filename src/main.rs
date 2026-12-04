use colored::*;
use std::io;
use rand::seq::SliceRandom;
use rand::thread_rng;
use std::thread;
use std::time::Duration;
use std::io::Write;
use rand::Rng;

fn main() {
    let zhuyv = vec![
        "你".to_string(),
        "我".to_string(),
        "他".to_string(),
        "你们".to_string(),
        "我们".to_string(),
        "他们".to_string(),
        "小狗".to_string(),
        "小猫".to_string(),
        "小鸟".to_string(),
        "鸡".to_string(),
        "花".to_string(),
        "小草".to_string(),
        "鸭子".to_string(),
        "风".to_string(),
        "小猪".to_string(), //28
        "小鱼".to_string(),
        "树".to_string(),
        "羊".to_string(),
		"大象".to_string(),
		"月亮".to_string(),
		"太阳".to_string(),
		"星星".to_string(),
		"炸弹".to_string(),
		"学生".to_string(),
		"老师".to_string(),
		"校长".to_string(),
		"教导主任".to_string(),
		"保安大叔".to_string(),
		
    ];
    let zhuangyv = vec![
        "在天空".to_string(),
        "在河里".to_string(),
        "在海里".to_string(),
        "在草原上".to_string(),
        "在树林里".to_string(),
        "在雨里".to_string(),
        "在家里".to_string(),
        "在公路上".to_string(),
        "在教室里".to_string(),
        "在办公室里".to_string(),
        "在游乐场里".to_string(),
        "在风中".to_string(),
        "在炎炎夏日里".to_string(), //32
        "在太空中".to_string(),
        "在运动场上".to_string(),
        "在快餐店里".to_string(),
        "在校园里".to_string(),
        "在公交车上".to_string(),
		"在云里".to_string(),
		"在厕所".to_string(),
		"在冰箱里".to_string(),
		"在梦里".to_string(),
		"在警察局里".to_string(),
		"在监狱里".to_string(),
		"在医院里".to_string(),
		"在食堂".to_string(),
		"在法庭".to_string(),
		"在战场".to_string(),
		"在超市".to_string(),
		"在火车站".to_string(),
		"在岩浆里".to_string(),
		"在餐厅".to_string(),
    ];
	
	let feel = vec! [
	    "开心地".to_string(),
		"伤心地".to_string(),
		"无趣地".to_string(),
		"成功地".to_string(),
		"失败地".to_string(),
		"咕咕地".to_string(),
		"愤怒地".to_string(),
		"疲倦地".to_string(),
		"困得".to_string(),
		"无语地".to_string(),
		"焦急地".to_string(),
		"快得".to_string(),
		"慢得".to_string(),
		"精力充沛地".to_string(),   //27
		"用力地".to_string(),
		"无力地".to_string(),
		"晕晕地".to_string(),
		"哭笑不得地".to_string(),
		"满头雾地".to_string(),
		"佛系地".to_string(),
		"薛定谔地".to_string(),
		"脚滑地".to_string(),
		"狡猾地".to_string(),
		"中二地".to_string(),
		"理直气壮地".to_string(),
		"颤抖地".to_string(),
		"口吐黑烟地".to_string(),
	];
	
	
	
	
	
    let weiyv = vec![
        "跑".to_string(),
        "跳".to_string(),
        "吃".to_string(),
        "喝".to_string(),
        "打".to_string(),
        "拿".to_string(),
        "扔".to_string(),
        "咬".to_string(),
        "摔".to_string(),
        "看".to_string(),
        "叫".to_string(),
        "踢".to_string(), //28
        "爬".to_string(),
        "趴".to_string(),
        "甩".to_string(),
        "啃".to_string(),
        "飞".to_string(),
        "踹".to_string(),
        "写".to_string(),
        "撕".to_string(),
        "拽".to_string(),
        "拍".to_string(),
		"撞".to_string(),
		"转".to_string(),
		"刮".to_string(),
		"顶".to_string(),
		"开".to_string(),
		"敲".to_string(),
		"照".to_string(),
    ];
    let bingyv = vec![
        "书".to_string(),
        "笔".to_string(),
        "本子".to_string(),
        "泡面".to_string(),
        "电脑".to_string(),
        "手机".to_string(),
        "薯片".to_string(),
        "薯条".to_string(),
        "辣条".to_string(),
        "作业".to_string(),
        "电视".to_string(),
        "键盘".to_string(),
        "空气".to_string(),
        "花".to_string(),
        "草".to_string(),
        "树".to_string(),
        "小狗".to_string(),
        "小猫".to_string(),
        "鸽子".to_string(),
        "鸡".to_string(),
        "空调".to_string(),
        "风扇".to_string(),
        "彩票".to_string(),
        "耳机".to_string(), //48
        "订书机".to_string(),
        "轿车".to_string(),
        "拖把".to_string(),
        "水果".to_string(),
        "蔬菜".to_string(),
        "面粉".to_string(),
        "鞋子".to_string(),
        "袜子".to_string(),
		"水".to_string(),
		"冰箱".to_string(),
		"大象".to_string(),
		"月亮".to_string(),
		"篮球".to_string(),
		"羽毛球".to_string(),
		"足球".to_string(),
		"炸弹".to_string(),
		"学生".to_string(),
		"老师".to_string(),
		"校长".to_string(),
		"安保大叔".to_string(),
		"自己".to_string(),
		"茶".to_string(),
		"奶茶".to_string(),
		"汉堡".to_string(),
    ];
	
	
	let zhuangtai = vec! [
	    "爆炸了".to_string(),
		"跑丢了".to_string(),
		"逝了".to_string(),
		"笑逝了".to_string(),
		"睡着了".to_string(),
		"摔倒了".to_string(),
		"爽了".to_string(),
		"绷住了".to_string(),
		"燃尽了".to_string(),
		"热死了".to_string(),
		"冻死了".to_string(),
		"饿坏了".to_string(),
		"裂开了".to_string(),
		"绷不住了".to_string(),
		"开心炸了".to_string(),
		"起飞了".to_string(),  //31
		"无语了".to_string(),
		"当场去世".to_string(),
		"离谱了".to_string(),
		"CPU烧了".to_string(),
		"困死了".to_string(),
		"烂了".to_string(),
		"润了".to_string(),
		"摆烂了".to_string(),
		"蚌埠住了".to_string(),
		"寄了".to_string(),
		"晕了".to_string(),
		"服了".to_string(),
		"专注了".to_string(),
		"游神了".to_string(),
		"死机了".to_string(),
	];
	
	
	
	let time = vec![
	    "a".to_string(),
		"昨天".to_string(),
		"前天".to_string(),
		"上午".to_string(),
		"下午".to_string(),
		"晚上".to_string(),
		"明天".to_string(),
		"去年".to_string(),
		"前年".to_string(),
		"今年".to_string(),
		"明年".to_string(),
		"不久".to_string(),
		"半夜".to_string(),
		"凌晨".to_string(),
	];
	
	
	
	
	
	let mut a_sentence = String::new();

    println!("{}","狗屁不通生成器".bright_blue());
    thread::sleep(Duration::from_secs(1));
    println!("{}","可能造出来的句子毫无意义(把可能……去掉？)".bright_blue());
	thread::sleep(Duration::from_secs(1));
	println!("{}","至于语法……你就别管了".bright_blue());
    thread::sleep(Duration::from_secs(1));
    println!("{}","输入1/2/3开始生成,exit退出,输入4进行空格,s用于保存".bright_blue());

    loop {
        let mut rng = thread_rng();
        

        let the_time;
		
		let zhuyv1 = zhuyv.choose(&mut rng).unwrap();
        let zhuangyv1 = zhuangyv.choose(&mut rng).unwrap();
		let feel1 = feel.choose(&mut rng).unwrap();
        let weiyv1 = weiyv.choose(&mut rng).unwrap();
        let binyv1 = bingyv.choose(&mut rng).unwrap();
		let zhuangtai1 = zhuangtai.choose(&mut rng).unwrap();
		let time1 = time.choose(&mut rng).unwrap();
		
		if time1 == "a" {
			let a_time = rng.gen_range(0..=2149);
			the_time = format!("公元{a_time}年")
		}else {
			the_time = time1.to_string();
		}
		

        let mut input = String::new();

        let _ =io::stdin().read_line(&mut input);

        let input = input.trim();


        match input {
            "1" => {
				let sentence = format!("{},{} {} {} {} {} {}",the_time,zhuyv1,zhuangyv1,feel1,weiyv1,binyv1,zhuangtai1);
                println!("{}","生成了句子: ".magenta());
                println!("{}",sentence.green());
                println!("   ");
                a_sentence = sentence;
            }
			"2" => {
				let sentence = format!("{},{} {} {} {} {} {}",the_time,binyv1,zhuangyv1,feel1,weiyv1,zhuyv1,zhuangtai1);
				println!("{}","生成了句子: ".magenta());
				println!("{}",sentence.green());
				println!("   ");
                a_sentence = sentence;
			}
			"3" => {
                let sentence = format!("{},{} {} {} {} {} {}",the_time,binyv1,zhuangtai1,zhuyv1,zhuangyv1,feel1,weiyv1);
				println!("{}","生成了句子: ".magenta());
				println!("{}",sentence.green());
				println!("   ");
                a_sentence = sentence;
			}
			"4" => {
				println!("    ");
				println!("    ");
				println!("    ");
				println!("    ");
				println!("    ");
				println!("    ");
				println!("    ");
			}
            "s" => {
                if a_sentence.is_empty() {
                    println!("{}","你需要生成1个句子才能保存".red());
                }
                else {
                    let mut file = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open("废话大赏.txt")
                        .expect("打开失败");

                    writeln!(file,"{}",a_sentence).expect("写入失败");
                    println!("{}","已保存到 废话大赏.txt".green());
                }
                println!("    ");
            }
            "exit" => {
                println!("{}","已退出".green());
                break;
            }
            _ => {
                println!("{}","没有此条命令".red());
                println!("   ");
                println!("   ");
            }
        }

    }

}