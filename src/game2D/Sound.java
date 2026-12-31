package game2D;

import java.io.*;
import javax.sound.sampled.*;

public class Sound extends Thread {

	String filename;	// The name of the file to play
	volatile boolean finished;	// A flag showing that the thread has finished
	boolean loop;		// Play the sound again and again until stopSound is called
	
	public Sound(String fname) {
		this(fname, false);
	}

	public Sound(String fname, boolean loop) {
		filename = fname;
		this.loop = loop;
		finished = false;
	}

	/**
	 * Ends the sound. Use this and not Thread.stop(), which
	 * throws an exception from Java 20 on.
	 */
	public void stopSound() {
		finished = true;
		interrupt();
	}

	/**
	 * run will play the actual sound but you should not call it directly.
	 * You need to call the 'start' method of your sound object (inherited
	 * from Thread, you do not need to declare your own). 'run' will
	 * eventually be called by 'start' when it has been scheduled by
	 * the process scheduler.
	 */
	public void run() {
		try {
			File file = new File(filename);
			AudioInputStream stream = AudioSystem.getAudioInputStream(file);
			AudioFormat	format = stream.getFormat();
			DataLine.Info info = new DataLine.Info(Clip.class, format);
			Clip clip = (Clip)AudioSystem.getLine(info);
			clip.open(stream);
			try {
				if (loop) clip.loop(Clip.LOOP_CONTINUOUSLY);
				else clip.start();
				Thread.sleep(100);
				while (!finished && clip.isRunning()) { Thread.sleep(100); }
			}
			finally { clip.close(); }
		}
		catch (Exception e) {	}
		finished = true;

	}
}
